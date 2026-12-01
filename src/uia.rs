//! Read geometry from a single hovered window's UI Automation tree.
use std::io;
use std::sync::mpsc::{self, Receiver, SyncSender};
use std::thread;

use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED,
};
use windows::Win32::UI::Accessibility::*;
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;

use crate::geometry::Rect;
use crate::selection::ControlBounds;

pub const CONTROLS_READY: u32 = 0x8000 + 13;
const PROVIDER_TIMEOUT_MS: u32 = 400;
const MAX_CONTROLS_PER_WINDOW: i32 = 2048;

const CONTAINERS: &[UIA_CONTROLTYPE_ID] = &[
    UIA_PaneControlTypeId,
    UIA_GroupControlTypeId,
    UIA_ListControlTypeId,
    UIA_TableControlTypeId,
    UIA_DataGridControlTypeId,
    UIA_TreeControlTypeId,
    UIA_DocumentControlTypeId,
    UIA_ToolBarControlTypeId,
    UIA_TabControlTypeId,
];
const CONTROLS: &[UIA_CONTROLTYPE_ID] = &[
    UIA_ButtonControlTypeId,
    UIA_EditControlTypeId,
    UIA_ComboBoxControlTypeId,
    UIA_MenuItemControlTypeId,
    UIA_MenuBarControlTypeId,
    UIA_MenuControlTypeId,
    UIA_CheckBoxControlTypeId,
    UIA_RadioButtonControlTypeId,
    UIA_SliderControlTypeId,
    UIA_TabItemControlTypeId,
    UIA_SplitButtonControlTypeId,
    UIA_HyperlinkControlTypeId,
    UIA_ImageControlTypeId,
    UIA_ListItemControlTypeId,
    UIA_TreeItemControlTypeId,
    UIA_DataItemControlTypeId,
];

#[derive(Clone, Copy)]
pub struct Query {
    pub capture: u64,
    pub window: isize,
}

pub struct Response {
    pub query: Query,
    pub controls: Vec<ControlBounds>,
}

pub struct Worker {
    requests: SyncSender<Query>,
    results: Receiver<Response>,
    pending: bool,
}

impl Worker {
    pub fn start(notify_window: isize) -> io::Result<Self> {
        let (requests, queue) = mpsc::sync_channel::<Query>(1);
        let (completed, results) = mpsc::channel();
        thread::Builder::new()
            .name("rustshot-uia".into())
            .spawn(move || {
                let Ok(first) = queue.recv() else { return };
                // All client interfaces are created, used, and released in this MTA.
                let initialized = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();
                let client = if initialized {
                    Client::new().ok()
                } else {
                    None
                };
                for query in std::iter::once(first).chain(queue) {
                    let controls = client
                        .as_ref()
                        .and_then(|client| client.controls(query.window).ok())
                        .unwrap_or_default();
                    if completed.send(Response { query, controls }).is_err() {
                        break;
                    }
                    // The message carries no pointers. The GUI owns the result receiver.
                    let _ = unsafe {
                        PostMessageW(
                            HWND(notify_window as *mut _),
                            CONTROLS_READY,
                            WPARAM(0),
                            LPARAM(0),
                        )
                    };
                }
                drop(client);
                if initialized {
                    unsafe { CoUninitialize() };
                }
            })?;
        Ok(Self {
            requests,
            results,
            pending: false,
        })
    }

    pub fn request(&mut self, query: Query) {
        if !self.pending {
            self.pending = self.requests.try_send(query).is_ok();
        }
    }

    pub fn ready(&mut self) -> Option<Response> {
        let response = self.results.try_recv().ok()?;
        self.pending = false;
        Some(response)
    }
}

struct Client {
    automation: IUIAutomation2,
    condition: IUIAutomationCondition,
    cache: IUIAutomationCacheRequest,
}

impl Client {
    fn new() -> windows::core::Result<Self> {
        unsafe {
            let automation: IUIAutomation2 =
                CoCreateInstance(&CUIAutomation8, None, CLSCTX_INPROC_SERVER)?;
            automation.SetConnectionTimeout(PROVIDER_TIMEOUT_MS)?;
            automation.SetTransactionTimeout(PROVIDER_TIMEOUT_MS)?;
            let condition = automation.ControlViewCondition()?;
            let cache = automation.CreateCacheRequest()?;
            cache.SetAutomationElementMode(AutomationElementMode_None)?;
            cache.AddProperty(UIA_BoundingRectanglePropertyId)?;
            cache.AddProperty(UIA_IsOffscreenPropertyId)?;
            cache.AddProperty(UIA_ControlTypePropertyId)?;
            Ok(Self {
                automation,
                condition,
                cache,
            })
        }
    }

    fn controls(&self, window: isize) -> windows::core::Result<Vec<ControlBounds>> {
        unsafe {
            // Query by the frozen window's HWND because the screenshot overlay
            // would otherwise be the element returned by a desktop point query.
            let root = self.automation.ElementFromHandle(HWND(window as *mut _))?;
            let elements =
                root.FindAllBuildCache(TreeScope_Descendants, &self.condition, &self.cache)?;
            Ok((0..elements.Length()?.min(MAX_CONTROLS_PER_WINDOW))
                .filter_map(|index| {
                    let element = elements.GetElement(index).ok()?;
                    if element.CachedIsOffscreen().ok()?.as_bool() {
                        return None;
                    }
                    let control = element.CachedControlType().ok()?;
                    let container = CONTAINERS.contains(&control);
                    if !container && !CONTROLS.contains(&control) {
                        return None;
                    }
                    let r = element.CachedBoundingRectangle().ok()?;
                    let rect = Rect {
                        left: r.left,
                        top: r.top,
                        right: r.right,
                        bottom: r.bottom,
                    };
                    (rect.width() > 0 && rect.height() > 0)
                        .then_some(ControlBounds { rect, container })
                })
                .collect())
        }
    }
}
