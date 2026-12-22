//! A window that replays scripted input, so tests can drive real dialogs
//! without a display server.

use std::{cell::RefCell, collections::VecDeque};

use super::{CursorPos, CursorShape, KeyEvent, Modifiers, MouseButton, Window, WindowEvent};
use crate::{error::Error, render::Canvas};

thread_local! {
    static NEXT: RefCell<VecDeque<VecDeque<Vec<WindowEvent>>>> =
        const { RefCell::new(VecDeque::new()) };
    static FRAME: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

/// Queues a window that replays `batches`. Windows opened on this thread
/// take queued scripts in order.
///
/// Each batch reaches the dialog at once, as if the events had queued up
/// while it was busy. Separate batches arrive one after another. Once every
/// batch is consumed the window reports a close request.
pub(crate) fn script(batches: Vec<Vec<WindowEvent>>) {
    NEXT.with(|next| next.borrow_mut().push_back(batches.into()));
}

/// Shows a dialog with no input and returns the pixels of the last full
/// frame it drew.
pub(crate) fn first_frame<T>(show: impl FnOnce() -> Result<T, Error>) -> Vec<u8> {
    script(Vec::new());
    show().unwrap();
    FRAME.with(|frame| std::mem::take(&mut *frame.borrow_mut()))
}

/// Takes the next window queued by [`script`], if any.
pub(crate) fn take() -> Option<ScriptedWindow> {
    NEXT.with(|next| next.borrow_mut().pop_front())
        .map(|batches| {
            ScriptedWindow {
                batches,
                pending: VecDeque::new(),
            }
        })
}

/// Moves the pointer to `(x, y)` in physical pixels.
pub(crate) fn move_to(x: i32, y: i32) -> WindowEvent {
    WindowEvent::CursorMove(CursorPos {
        x: x as i16,
        y: y as i16,
    })
}

/// A left press, without its release.
pub(crate) fn press() -> WindowEvent {
    WindowEvent::ButtonPress(MouseButton::Left, Modifiers::empty())
}

/// A left release.
pub(crate) fn release() -> WindowEvent {
    WindowEvent::ButtonRelease(MouseButton::Left, Modifiers::empty())
}

/// A key press for `keysym`.
pub(crate) fn key(keysym: u32) -> WindowEvent {
    WindowEvent::KeyPress(KeyEvent {
        keysym,
        modifiers: Modifiers::empty(),
    })
}

/// A paced left click at `(x, y)`, as separate batches.
pub(crate) fn click_at(x: i32, y: i32) -> Vec<Vec<WindowEvent>> {
    vec![vec![move_to(x, y)], vec![press()], vec![release()]]
}

/// Text typed into the focused input, one batch per character.
pub(crate) fn type_text(text: &str) -> Vec<Vec<WindowEvent>> {
    text.chars()
        .map(|c| vec![WindowEvent::TextInput(c)])
        .collect()
}

pub(crate) struct ScriptedWindow {
    batches: VecDeque<Vec<WindowEvent>>,
    pending: VecDeque<WindowEvent>,
}

impl Window for ScriptedWindow {
    fn set_title(&mut self, _: &str) -> Result<(), Error> {
        Ok(())
    }

    fn set_contents(&mut self, canvas: &Canvas) -> Result<(), Error> {
        FRAME.with(|frame| *frame.borrow_mut() = canvas.pixels().to_vec());
        Ok(())
    }

    fn set_contents_rects(&mut self, _: &Canvas, _: &[(u32, u32, u32, u32)]) -> Result<(), Error> {
        Ok(())
    }

    fn show(&mut self) -> Result<(), Error> {
        Ok(())
    }

    fn wait_for_event(&mut self) -> Result<WindowEvent, Error> {
        if self.pending.is_empty()
            && let Some(batch) = self.batches.pop_front()
        {
            self.pending.extend(batch);
        }
        Ok(self
            .pending
            .pop_front()
            .unwrap_or(WindowEvent::CloseRequested))
    }

    fn poll_for_event(&mut self) -> Result<Option<WindowEvent>, Error> {
        Ok(self.pending.pop_front())
    }

    fn start_drag(&mut self) -> Result<(), Error> {
        Ok(())
    }

    fn scale_factor(&self) -> f32 {
        1.0
    }

    fn set_cursor(&mut self, _: CursorShape) -> Result<(), Error> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn next(window: &mut ScriptedWindow) -> WindowEvent {
        window.wait_for_event().unwrap()
    }

    #[test]
    fn batches_queue_together_and_end_in_a_close() {
        let mut batches = click_at(3, 4);
        batches.push(vec![key(0xff0d), WindowEvent::TextInput('a')]);
        batches.extend(type_text("b"));
        script(batches);
        let mut window = take().unwrap();
        assert!(take().is_none());

        assert!(matches!(
            next(&mut window),
            WindowEvent::CursorMove(CursorPos {
                x: 3,
                y: 4
            })
        ));
        assert!(window.poll_for_event().unwrap().is_none());
        assert!(matches!(next(&mut window), WindowEvent::ButtonPress(..)));
        assert!(matches!(next(&mut window), WindowEvent::ButtonRelease(..)));

        assert!(matches!(next(&mut window), WindowEvent::KeyPress(k) if k.keysym == 0xff0d));
        assert!(matches!(
            window.poll_for_event().unwrap(),
            Some(WindowEvent::TextInput('a'))
        ));
        assert!(window.poll_for_event().unwrap().is_none());

        assert!(matches!(next(&mut window), WindowEvent::TextInput('b')));
        assert!(matches!(next(&mut window), WindowEvent::CloseRequested));
    }
}
