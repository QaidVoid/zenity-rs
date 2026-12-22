//! X11 backend implementation.

use std::{ops::Deref, rc::Rc};

use kbvm::{
    lookup::LookupTable,
    xkb::{Context, Keymap, rmlvo::Group, x11::KbvmX11Ext},
};
use x11rb::{
    connection::Connection as X11rbConnection,
    properties::WmSizeHints,
    protocol::{
        Event, shm,
        xproto::{
            self, AtomEnum, ClientMessageEvent, ConfigureWindowAux, ConnectionExt as _,
            CreateWindowAux, EventMask, ImageFormat, KeyButMask, PropMode, StackMode, VisualClass,
            WindowClass,
        },
    },
    rust_connection::RustConnection,
    wrapper::ConnectionExt as _,
};

use super::{
    CursorPos, CursorShape, DisplayConnection, KeyEvent, Modifiers, MouseButton, ScrollDirection,
    Window, WindowEvent,
};
use crate::{
    error::{Error, X11Error},
    render::Canvas,
};

x11rb::atom_manager! {
    pub Atoms: AtomCookie {
        UTF8_STRING,

        WM_PROTOCOLS,
        WM_DELETE_WINDOW,

        _NET_WM_NAME,
        _NET_WM_WINDOW_TYPE,
        _NET_WM_WINDOW_TYPE_DIALOG,
        _NET_WM_STATE,
        _NET_WM_STATE_MODAL,

        _NET_WM_MOVERESIZE,

        _XKB_RULES_NAMES,
    }
}

enum WindowType {
    Dialog,
}

#[derive(Clone)]
pub(crate) struct Connection {
    inner: Rc<RustConnection>,
    screen: usize,
}

impl Deref for Connection {
    type Target = RustConnection;

    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

impl DisplayConnection for Connection {
    type Window = X11Window;

    fn connect() -> Result<Self, Error> {
        let (conn, screen) = x11rb::connect(None)?;
        Ok(Self {
            inner: Rc::new(conn),
            screen,
        })
    }

    fn create_window(&self, width: u16, height: u16) -> Result<Self::Window, Error> {
        X11Window::create(self.clone(), width, height)
    }
}

const MOVERESIZE_MOVE: u32 = 8;

// X11 cursor font character constants
const XC_LEFT_PTR: u16 = 68; // Default arrow
const XC_XTERM: u16 = 152; // Text I-beam

pub(crate) struct X11Window {
    atoms: Atoms,
    conn: Connection,
    window: xproto::Window,
    gc: xproto::Gcontext,
    lookup_table: LookupTable,
    cursor_text: xproto::Cursor,
    current_cursor: CursorShape,
    /// Reusable buffer for ARGB pixel uploads via `PutImage` (the non-SHM fallback).
    upload_buf: Vec<u8>,
    /// Optional MIT-SHM shared memory segment for zero-copy pixel uploads.
    /// `None` when MIT-SHM is unavailable; we fall back to `PutImage` over the socket.
    shm: Option<X11Shm>,
}

/// MIT-SHM shared memory segment for zero-copy pixel uploads to the X server.
///
/// The server reads the shared segment directly instead of the client shipping
/// pixels over the X11 socket (`PutImage`). This mirrors what the Wayland
/// backend already does via `wl_shm_pool`.
///
/// Backing store is an anonymous `memfd_create` file mapped into both processes
/// via `shm::attach_fd` (MIT-SHM >= 1.2). Unlike the classic SysV `shmget` path,
/// memfd has no `shmmax` size limit and no global IPC namespace, so allocation
/// effectively never fails on a local server - there is no `PutImage` fallback
/// in practice. The memfd is never linked, so it is reclaimed automatically once
/// both sides close their fds.
struct X11Shm {
    conn: Connection,
    seg: shm::Seg,
    window: xproto::Window,
    gc: xproto::Gcontext,
    /// Shared pixel buffer (`width * height * 4` bytes), ARGB premultiplied.
    data: memmap2::MmapMut,
    width: u32,
    height: u32,
}

impl X11Shm {
    /// Tries to set up a shared memory segment. Returns `None` (so the caller
    /// falls back to `PutImage`) if MIT-SHM is unavailable, too old (< 1.2), or
    /// setup fails.
    fn try_new(
        conn: Connection,
        window: xproto::Window,
        gc: xproto::Gcontext,
        width: u32,
        height: u32,
    ) -> Option<Self> {
        use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};

        // Extension-present + version check. attach_fd needs MIT-SHM >= 1.2.
        let v = shm::query_version(&conn.inner).ok()?.reply().ok()?;
        if !(v.major_version > 1 || (v.major_version == 1 && v.minor_version >= 2)) {
            return None;
        }

        let len = (width as usize)
            .checked_mul(4)?
            .checked_mul(height as usize)?;

        // Anonymous, never-linked memory file.
        let fd = unsafe { libc::memfd_create(c"zenity-rs".as_ptr(), libc::MFD_CLOEXEC) };
        if fd < 0 {
            return None;
        }
        let fd: OwnedFd = unsafe { OwnedFd::from_raw_fd(fd) };

        if unsafe { libc::ftruncate(fd.as_raw_fd(), len as i64) } < 0 {
            return None;
        }

        let data = match unsafe { memmap2::MmapMut::map_mut(&fd) } {
            Ok(m) => m,
            Err(_) => return None,
        };

        // Hand a dup'd fd to the server; we keep ours for the mapping.
        let server_fd = match fd.try_clone() {
            Ok(f) => f,
            Err(_) => return None,
        };

        let seg = conn.inner.generate_id().ok()?;
        if shm::attach_fd(&conn.inner, seg, server_fd, false).is_err() {
            return None;
        }

        Some(X11Shm {
            conn,
            seg,
            window,
            gc,
            data,
            width,
            height,
        })
    }

    /// Uploads the whole canvas via a single `ShmPutImage`.
    fn put_full(&mut self, canvas: &Canvas) -> Result<(), Error> {
        let stride = self.width * 4;
        let dst = &mut self.data[..];
        canvas.blit_argb_rect(0, 0, self.width, self.height, dst, stride);
        shm::put_image(
            &self.conn.inner,
            self.window,
            self.gc,
            self.width as u16,
            self.height as u16,
            0,
            0,
            self.width as u16,
            self.height as u16,
            0,
            0,
            24,
            u8::from(ImageFormat::Z_PIXMAP),
            false,
            self.seg,
            0,
        )?;
        Ok(())
    }

    /// Uploads only the given dirty rectangles. The segment retains previous
    /// pixels, so unchanged regions stay correct - this matches the Wayland
    /// `damage_buffer` model.
    fn put_rects(&mut self, canvas: &Canvas, rects: &[(u32, u32, u32, u32)]) -> Result<(), Error> {
        let stride = self.width * 4;
        let dst = &mut self.data[..];
        let (cw, ch) = (self.width, self.height);
        for &(x, y, w, h) in rects {
            let (x, y) = (x.min(cw), y.min(ch));
            let (w, h) = (w.min(cw.saturating_sub(x)), h.min(ch.saturating_sub(y)));
            if w == 0 || h == 0 {
                continue;
            }
            canvas.blit_argb_rect(x, y, w, h, dst, stride);
            shm::put_image(
                &self.conn.inner,
                self.window,
                self.gc,
                cw as u16,
                ch as u16,
                x as u16,
                y as u16,
                w as u16,
                h as u16,
                x as i16,
                y as i16,
                24,
                u8::from(ImageFormat::Z_PIXMAP),
                false,
                self.seg,
                0,
            )?;
        }
        Ok(())
    }

    /// Round-trip so the server has processed every queued `ShmPutImage`
    /// (and finished reading the segment) before we reuse it next frame.
    /// Without this, back-to-back frames can tear as we overwrite memory the
    /// server has not yet read. X requests are ordered, so a reply arriving
    /// guarantees all earlier requests are done.
    fn sync(&self) -> Result<(), Error> {
        self.conn.inner.get_input_focus()?.reply()?;
        Ok(())
    }
}

impl Drop for X11Shm {
    fn drop(&mut self) {
        // Release the server's fd promptly. Our MmapMut and OwnedFd drop on
        // their own, and the memfd is reclaimed once both fds are closed.
        let _ = shm::detach(&self.conn.inner, self.seg);
    }
}

impl X11Window {
    fn create(conn: Connection, width: u16, height: u16) -> Result<Self, Error> {
        let atoms = Atoms::new(&conn.inner)?.reply()?;

        let screen = conn
            .inner
            .setup()
            .roots
            .get(conn.screen)
            .ok_or(Error::X11(X11Error::NoVisual))?;

        // Find a 24-bit TrueColor visual
        let visuals = screen
            .allowed_depths
            .iter()
            .flat_map(|d| d.visuals.iter().map(move |vis| (vis, d.depth)));

        let mut vid = None;
        for (vty, depth) in visuals {
            if depth == 24
                && vty.class == VisualClass::TRUE_COLOR
                && vty.red_mask == 0xff0000
                && vty.green_mask == 0xff00
                && vty.blue_mask == 0xff
            {
                vid = Some(vty.visual_id);
                break;
            }
        }

        let vid = vid.ok_or(Error::X11(X11Error::NoVisual))?;

        let attrs = CreateWindowAux::new()
            .event_mask(
                EventMask::EXPOSURE
                    | EventMask::STRUCTURE_NOTIFY
                    | EventMask::VISIBILITY_CHANGE
                    | EventMask::KEY_PRESS
                    | EventMask::KEY_RELEASE
                    | EventMask::PROPERTY_CHANGE
                    | EventMask::POINTER_MOTION
                    | EventMask::ENTER_WINDOW
                    | EventMask::LEAVE_WINDOW
                    | EventMask::BUTTON_PRESS
                    | EventMask::BUTTON_RELEASE,
            )
            .border_pixel(0)
            .colormap(0);

        let window = conn.generate_id()?;
        conn.inner
            .create_window(
                24,
                window,
                screen.root,
                0,
                0,
                width,
                height,
                0,
                WindowClass::INPUT_OUTPUT,
                vid,
                &attrs,
            )?
            .check()?;

        let gc = conn.generate_id()?;
        conn.create_gc(
            gc,
            window,
            &xproto::CreateGCAux::new().graphics_exposures(0),
        )?;

        // Opt into getting ClientMessage event on close instead of SIGTERM
        conn.change_property32(
            PropMode::REPLACE,
            window,
            atoms.WM_PROTOCOLS,
            AtomEnum::ATOM,
            &[atoms.WM_DELETE_WINDOW],
        )?;

        // Configure size hints to prevent resizing
        WmSizeHints {
            max_size: Some((width.into(), height.into())),
            min_size: Some((width.into(), height.into())),
            ..Default::default()
        }
        .set_normal_hints(&conn.inner, window)?
        .check()?;

        let lookup_table = load_keymap(&conn, screen.root, atoms._XKB_RULES_NAMES)
            .to_builder()
            .build_lookup_table();

        // Create cursors from the cursor font for the default arrow only.
        // IMPORTANT: do NOT set any window cursor during creation — letting the
        // compositor/WM choose the initial cursor allows it to follow themes.
        //
        // We'll create a glyph cursor for the I-beam so we can explicitly set it
        // when entering text fields. When leaving the text field we'll clear the
        // window cursor (set cursor to 0) so the compositor can restore the
        // themed default pointer.
        let cursor_font = conn.generate_id()?;
        conn.open_font(cursor_font, b"cursor")?;

        let cursor_default = conn.generate_id()?;
        conn.create_glyph_cursor(
            cursor_default,
            cursor_font,
            cursor_font,
            XC_LEFT_PTR,
            XC_LEFT_PTR + 1,
            0,
            0,
            0, // foreground: black
            0xffff,
            0xffff,
            0xffff, // background: white
        )?;

        let cursor_text = conn.generate_id()?;
        conn.create_glyph_cursor(
            cursor_text,
            cursor_font,
            cursor_font,
            XC_XTERM,
            XC_XTERM + 1,
            0,
            0,
            0,
            0xffff,
            0xffff,
            0xffff,
        )?;

        conn.close_font(cursor_font)?;

        // Try to set up a MIT-SHM segment for fast uploads; falls back to None.
        let shm = X11Shm::try_new(conn.clone(), window, gc, width as u32, height as u32);

        let win = X11Window {
            atoms,
            conn,
            window,
            gc,
            lookup_table,
            cursor_text,
            current_cursor: CursorShape::Default,
            upload_buf: Vec::new(),
            shm,
        };
        let wm_class = crate::app_id::wm_class();
        win.set_class(&wm_class)?;
        win.set_window_type(WindowType::Dialog)?;
        if let Some(parent) = super::parent_window() {
            win.set_transient_for(parent)?;
        }
        if super::modal() {
            win.set_modal()?;
        }

        Ok(win)
    }

    fn set_transient_for(&self, parent: xproto::Window) -> Result<(), Error> {
        self.conn
            .change_property32(
                PropMode::REPLACE,
                self.window,
                AtomEnum::WM_TRANSIENT_FOR,
                AtomEnum::WINDOW,
                &[parent],
            )?
            .check()?;
        Ok(())
    }

    fn set_class(&self, cls: &[u8]) -> Result<(), Error> {
        self.conn
            .change_property8(
                PropMode::REPLACE,
                self.window,
                AtomEnum::WM_CLASS,
                AtomEnum::STRING,
                cls,
            )?
            .check()?;
        Ok(())
    }

    fn set_modal(&self) -> Result<(), Error> {
        self.conn
            .change_property32(
                PropMode::REPLACE,
                self.window,
                self.atoms._NET_WM_STATE,
                AtomEnum::ATOM,
                &[self.atoms._NET_WM_STATE_MODAL],
            )?
            .check()?;
        Ok(())
    }

    fn set_window_type(&self, ty: WindowType) -> Result<(), Error> {
        let atom = match ty {
            WindowType::Dialog => self.atoms._NET_WM_WINDOW_TYPE_DIALOG,
        };
        self.conn
            .change_property32(
                PropMode::REPLACE,
                self.window,
                self.atoms._NET_WM_WINDOW_TYPE,
                AtomEnum::ATOM,
                &[atom],
            )?
            .check()?;
        Ok(())
    }

    fn cvt_event(&mut self, ev: Event) -> Option<WindowEvent> {
        Some(match ev {
            Event::ClientMessage(msg) if msg.data.as_data32()[0] == self.atoms.WM_DELETE_WINDOW => {
                WindowEvent::CloseRequested
            }
            Event::KeyPress(press) if press.event == self.window => {
                let modifiers = convert_modifiers(press.state);
                let keycode = kbvm::Keycode::from_x11(press.detail.into());
                let (mods, group) = convert_to_kbvm_mods(press.state);
                let lookup = self.lookup_table.lookup(group, mods, keycode);

                let keysym = lookup.into_iter().next().map(|p| p.keysym().0).unwrap_or(0);

                // Get character from lookup and emit TextInput for printable characters
                let ch: Option<char> = lookup.into_iter().flat_map(|p| p.char()).next();
                if let Some(c) = ch
                    && !c.is_control()
                    && !modifiers.contains(Modifiers::CTRL)
                {
                    return Some(WindowEvent::TextInput(c));
                }

                WindowEvent::KeyPress(KeyEvent {
                    keysym,
                    modifiers,
                })
            }
            Event::KeyRelease(release) if release.event == self.window => {
                let modifiers = convert_modifiers(release.state);
                let keycode = kbvm::Keycode::from_x11(release.detail.into());
                let (mods, group) = convert_to_kbvm_mods(release.state);
                let keysym = self
                    .lookup_table
                    .lookup(group, mods, keycode)
                    .into_iter()
                    .next()
                    .map(|p| p.keysym().0)
                    .unwrap_or(0);

                WindowEvent::KeyRelease(KeyEvent {
                    keysym,
                    modifiers,
                })
            }
            Event::Expose(ex) if ex.count == 0 => WindowEvent::RedrawRequested,
            Event::EnterNotify(e) => {
                WindowEvent::CursorEnter(CursorPos {
                    x: e.event_x,
                    y: e.event_y,
                })
            }
            Event::LeaveNotify(_) => WindowEvent::CursorLeave,
            Event::MotionNotify(e) => {
                WindowEvent::CursorMove(CursorPos {
                    x: e.event_x,
                    y: e.event_y,
                })
            }
            Event::ButtonPress(e) => {
                match e.detail {
                    4 => return Some(WindowEvent::Scroll(ScrollDirection::Up)),
                    5 => return Some(WindowEvent::Scroll(ScrollDirection::Down)),
                    _ => {
                        let mods = convert_modifiers(e.state);
                        mouse_button(e.detail).map(|mb| WindowEvent::ButtonPress(mb, mods))?
                    }
                }
            }
            Event::ButtonRelease(e) => {
                match e.detail {
                    4 | 5 => return None,
                    _ => {
                        let mods = convert_modifiers(e.state);
                        mouse_button(e.detail).map(|mb| WindowEvent::ButtonRelease(mb, mods))?
                    }
                }
            }
            _ => return None,
        })
    }
}

/// Reads the server's keymap, or compiles one from the RMLVO names the server
/// publishes on the root window when that fails. kbvm cannot read keymaps whose
/// key types leave a level unnamed, such as the one `numpad:mac` produces,
/// because it asks the server for the name of atom 0.
fn load_keymap(conn: &Connection, root: xproto::Window, rules_names: xproto::Atom) -> Keymap {
    let from_server = conn
        .setup_xkb_extension()
        .and_then(|_| conn.get_xkb_core_device_id())
        .and_then(|device| conn.get_xkb_keymap(device));
    if let Ok(keymap) = from_server {
        return keymap;
    }

    let value = conn
        .get_property(false, root, rules_names, AtomEnum::STRING, 0, 1024)
        .ok()
        .and_then(|cookie| cookie.reply().ok())
        .map(|reply| reply.value)
        .unwrap_or_default();
    let value = String::from_utf8_lossy(&value);
    let mut fields = value.split('\0').map(|s| Some(s).filter(|s| !s.is_empty()));
    let [rules, model, layout, variant, options] = std::array::from_fn(|_| fields.next().flatten());

    let groups: Option<Vec<Group>> = layout.map(|layout| {
        Group::from_layouts_and_variants(layout, variant.unwrap_or_default()).collect()
    });
    let options: Option<Vec<&str>> = options.map(|options| options.split(',').collect());
    Context::default().keymap_from_names(
        Vec::new(),
        rules,
        model,
        groups.as_deref(),
        options.as_deref(),
    )
}

fn convert_modifiers(state: KeyButMask) -> Modifiers {
    let mut mods = Modifiers::empty();
    if state.contains(KeyButMask::SHIFT) {
        mods |= Modifiers::SHIFT;
    }
    if state.contains(KeyButMask::CONTROL) {
        mods |= Modifiers::CTRL;
    }
    if state.contains(KeyButMask::MOD1) {
        mods |= Modifiers::ALT;
    }
    if state.contains(KeyButMask::MOD4) {
        mods |= Modifiers::SUPER;
    }
    mods
}

/// The low byte of the core X11 key state holds the eight real modifiers in
/// the same bit order kbvm uses; XKB stores the effective group in bits 13-14.
fn convert_to_kbvm_mods(state: KeyButMask) -> (kbvm::ModifierMask, kbvm::GroupIndex) {
    let state = u32::from(u16::from(state));
    (
        kbvm::ModifierMask(state & 0xff),
        kbvm::GroupIndex((state >> 13) & 0x3),
    )
}

impl Window for X11Window {
    fn set_title(&mut self, title: &str) -> Result<(), Error> {
        let title = if title.ends_with('\0') {
            title.to_string()
        } else {
            format!("{title}\0")
        };

        self.conn
            .change_property8(
                PropMode::REPLACE,
                self.window,
                AtomEnum::WM_NAME,
                AtomEnum::STRING,
                title.as_bytes(),
            )?
            .check()?;
        self.conn
            .change_property8(
                PropMode::REPLACE,
                self.window,
                self.atoms._NET_WM_NAME,
                self.atoms.UTF8_STRING,
                title.as_bytes(),
            )?
            .check()?;

        Ok(())
    }

    fn set_contents(&mut self, canvas: &Canvas) -> Result<(), Error> {
        // Fast path: shared memory upload (no socket bulk transfer).
        if let Some(shm) = self.shm.as_mut()
            && canvas.width() == shm.width
            && canvas.height() == shm.height
        {
            shm.put_full(canvas)?;
            shm.sync()?;
            return Ok(());
        }

        // Fallback: PutImage over the socket.
        canvas.argb_into(&mut self.upload_buf);
        self.conn
            .put_image(
                ImageFormat::Z_PIXMAP,
                self.window,
                self.gc,
                canvas.width().try_into().unwrap(),
                canvas.height().try_into().unwrap(),
                0,
                0,
                0,
                24,
                &self.upload_buf,
            )?
            .check()?;
        Ok(())
    }

    fn set_contents_rects(
        &mut self,
        canvas: &Canvas,
        rects: &[(u32, u32, u32, u32)],
    ) -> Result<(), Error> {
        let cw = canvas.width();
        let ch = canvas.height();
        if rects.is_empty() {
            return Ok(());
        }
        // A single full-surface rect is just a full upload.
        if rects.len() == 1
            && rects[0].0 == 0
            && rects[0].1 == 0
            && rects[0].2 == cw
            && rects[0].3 == ch
        {
            return self.set_contents(canvas);
        }

        // Fast path: shared memory partial upload, one ShmPutImage per dirty rect.
        if let Some(shm) = self.shm.as_mut()
            && canvas.width() == shm.width
            && canvas.height() == shm.height
        {
            shm.put_rects(canvas, rects)?;
            shm.sync()?;
            return Ok(());
        }

        // Fallback: PutImage over the socket.
        for &(x, y, w, h) in rects {
            // Clamp to canvas bounds defensively.
            let (x, y) = (x.min(cw), y.min(ch));
            let (w, h) = (w.min(cw.saturating_sub(x)), h.min(ch.saturating_sub(y)));
            if w == 0 || h == 0 {
                continue;
            }
            canvas.argb_rect_into(x, y, w, h, &mut self.upload_buf);
            // PutImage src offset is (0,0); data is the extracted sub-rect.
            self.conn
                .put_image(
                    ImageFormat::Z_PIXMAP,
                    self.window,
                    self.gc,
                    w.try_into().unwrap(),
                    h.try_into().unwrap(),
                    x.try_into().unwrap(),
                    y.try_into().unwrap(),
                    0,
                    24,
                    &self.upload_buf,
                )?
                .check()?;
        }
        Ok(())
    }

    fn show(&mut self) -> Result<(), Error> {
        self.conn.map_window(self.window)?;
        self.conn.configure_window(
            self.window,
            &ConfigureWindowAux::new().stack_mode(StackMode::ABOVE),
        )?;
        self.conn.flush()?;
        Ok(())
    }

    fn wait_for_event(&mut self) -> Result<WindowEvent, Error> {
        loop {
            let ev = self.conn.wait_for_event()?;
            if let Some(ev) = self.cvt_event(ev) {
                return Ok(ev);
            }
        }
    }

    fn poll_for_event(&mut self) -> Result<Option<WindowEvent>, Error> {
        loop {
            match self.conn.poll_for_event()? {
                Some(ev) => {
                    if let Some(ev) = self.cvt_event(ev) {
                        return Ok(Some(ev));
                    }
                }
                None => return Ok(None),
            }
        }
    }

    fn start_drag(&mut self) -> Result<(), Error> {
        let pointer = self.conn.query_pointer(self.window)?.reply()?;

        let window_pos = self
            .conn
            .translate_coordinates(self.window, pointer.root, 0, 0)?
            .reply()?;

        let x = (window_pos.dst_x + pointer.win_x) as u32;
        let y = (window_pos.dst_y + pointer.win_y) as u32;

        self.conn
            .send_event(
                false,
                pointer.root,
                EventMask::SUBSTRUCTURE_NOTIFY | EventMask::SUBSTRUCTURE_REDIRECT,
                ClientMessageEvent::new(
                    32,
                    self.window,
                    self.atoms._NET_WM_MOVERESIZE,
                    [x, y, MOVERESIZE_MOVE, 1, 1],
                ),
            )?
            .check()?;

        Ok(())
    }

    fn scale_factor(&self) -> f32 {
        super::DEFAULT_SCALE
    }

    fn set_cursor(&mut self, shape: CursorShape) -> Result<(), Error> {
        if self.current_cursor == shape {
            return Ok(());
        }

        // When entering a text field set an I-beam glyph cursor.
        // When leaving (switching back to Default) clear the window cursor
        // (cursor = 0) so the compositor/WM can restore the themed default.
        let cursor_id: u32 = match shape {
            CursorShape::Text => self.cursor_text,
            CursorShape::Default => 0, // clear the cursor attribute
        };

        self.conn.change_window_attributes(
            self.window,
            &xproto::ChangeWindowAttributesAux::new().cursor(cursor_id),
        )?;
        self.conn.flush()?;

        self.current_cursor = shape;
        Ok(())
    }
}

fn mouse_button(detail: u8) -> Option<MouseButton> {
    Some(match detail {
        1 => MouseButton::Left,
        2 => MouseButton::Middle,
        3 => MouseButton::Right,
        _ => return None,
    })
}
