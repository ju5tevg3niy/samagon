use std::ffi::CString;
use std::marker::PhantomData;
use std::mem::MaybeUninit;
use std::ptr;
use std::ptr::NonNull;
use std::sync::OnceLock;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;
use std::thread;
use std::thread::ThreadId;

use anyhow::Context;

use crate::math::Size2i;
use crate::math::Vec2f;
use crate::sys;
use crate::utils;

use super::events::SmgnEvent;
use super::events::SmgnEventProvider;

static SDL3_MAIN_THREAD: OnceLock<ThreadId> = OnceLock::new();
static SDL3_INITIALIZED: AtomicBool = AtomicBool::new(false);

#[derive(Debug)]
pub enum SDL3VSyncType {
    Disabled,
    Adaptive,
    EveryRefresh,
    EverySecondRefresh,
}

#[derive(Debug)]
pub enum SDL3PixelFormat {
    RGBA32,
}

#[derive(Debug)]
pub struct SDL3Wrapper {
    _block_send_sync: PhantomData<*mut ()>,
}

impl<'sdl> SDL3Wrapper {
    pub fn init() -> anyhow::Result<Self> {
        let thread_id = thread::current().id();

        let sdl3_main_thread_id = SDL3_MAIN_THREAD.get_or_init(|| thread_id);

        if *sdl3_main_thread_id != thread_id {
            anyhow::bail!("attempt to create SDL3 from multiple threads");
        }

        let was_initialized = SDL3_INITIALIZED.swap(true, Ordering::Acquire);

        if was_initialized {
            anyhow::bail!("attempt to create SDL3 twice");
        }

        let init_result = unsafe { sys::smgn_sdl_init() };

        if !init_result {
            SDL3_INITIALIZED.store(false, Ordering::Release);

            anyhow::bail!("failed to initialize SDL3");
        }

        Ok(SDL3Wrapper {
            _block_send_sync: PhantomData,
        })
    }

    pub fn create_window(&'sdl self) -> anyhow::Result<Window<'sdl>> {
        let Some(window_ptr) = NonNull::new(unsafe { sys::smgn_sdl_window_create() }) else {
            anyhow::bail!("failed to create SDL3 window");
        };

        Ok(Window {
            window_ptr,
            _sdl: PhantomData,
        })
    }

    pub fn get_event_provider(&'sdl self) -> SDL3EventProvider<'sdl> {
        SDL3EventProvider {
            _sdl: PhantomData,
            event_buf: Default::default(),
        }
    }

    pub fn create_surface(
        &'sdl self,
        width: i32,
        height: i32,
        format: SDL3PixelFormat,
    ) -> anyhow::Result<Surface<'sdl>> {
        let cformat: sys::SDL_PixelFormat::Type = match format {
            SDL3PixelFormat::RGBA32 => sys::SDL_PixelFormat::SDL_PIXELFORMAT_RGBA32,
        };

        let Some(surface_ptr) =
            NonNull::new(unsafe { sys::smgn_sdl_surface_create(width, height, cformat) })
        else {
            anyhow::bail!(
                "failed to create SDL3 surface ({width}x{height} {format:?} ({cformat:#08x}))"
            );
        };

        Ok(Surface {
            surface_ptr,
            _sdl: PhantomData,
        })
    }
}

impl Drop for SDL3Wrapper {
    fn drop(&mut self) {
        unsafe { sys::smgn_sdl_quit() };

        SDL3_INITIALIZED.store(false, Ordering::Release);
    }
}

#[derive(Debug)]
pub struct Surface<'sdl> {
    surface_ptr: NonNull<sys::SDL_Surface>,
    _sdl: PhantomData<&'sdl SDL3Wrapper>,
}

impl Surface<'_> {
    pub fn write_pixels(
        &self,
        pixels: &[u8],
        width: i32,
        height: i32,
        format: SDL3PixelFormat,
        x: i32,
        y: i32,
    ) -> anyhow::Result<()> {
        let (cformat, byte_count) = match format {
            SDL3PixelFormat::RGBA32 => (sys::SDL_PixelFormat::SDL_PIXELFORMAT_RGBA32, 4),
        };

        let expected_byte_count = (width * height * byte_count) as usize;
        let actual_byte_count = pixels.len();

        anyhow::ensure!(
            expected_byte_count == actual_byte_count,
            "pixel data's byte count mismatch: expected {}, found {}",
            expected_byte_count,
            actual_byte_count
        );

        let res = unsafe {
            sys::smgn_sdl_surface_write_pixels(
                self.surface_ptr.as_ptr(),
                width,
                height,
                cformat,
                pixels.as_ptr(),
                width * byte_count,
                x,
                y,
            )
        };

        anyhow::ensure!(res, "failed to write pixels to SDL3 surface");

        Ok(())
    }

    pub fn width(&self) -> i32 {
        unsafe { ptr::addr_of!((*self.surface_ptr.as_ptr()).w).read() }
    }

    pub fn height(&self) -> i32 {
        unsafe { ptr::addr_of!((*self.surface_ptr.as_ptr()).h).read() }
    }

    pub fn dimensions(&self) -> Size2i {
        Size2i::new(self.width(), self.height())
    }
}

impl Drop for Surface<'_> {
    fn drop(&mut self) {
        unsafe { sys::smgn_sdl_surface_nuke(self.surface_ptr.as_ptr()) };
    }
}

#[derive(Debug)]
pub struct Window<'sdl> {
    window_ptr: NonNull<sys::SDL_Window>,
    _sdl: PhantomData<&'sdl SDL3Wrapper>,
}

impl<'sdl, 'window> Window<'sdl> {
    pub fn create_renderer(&'window self) -> anyhow::Result<Renderer<'sdl, 'window>> {
        let Some(renderer_ptr) =
            NonNull::new(unsafe { sys::smgn_sdl_renderer_create(self.window_ptr.as_ptr()) })
        else {
            anyhow::bail!(
                "failed to crate SDL3 renderer for window {:?}",
                self.window_ptr
            );
        };

        Ok(Renderer {
            renderer_ptr,
            _window: PhantomData,
        })
    }

    pub fn set_title(&self, title: &str) -> anyhow::Result<()> {
        let title =
            utils::convert_str_to_cstring(title).context("failed to convert title to CString")?;

        let res =
            unsafe { sys::smgn_sdl_window_set_title(self.window_ptr.as_ptr(), title.as_ptr()) };

        anyhow::ensure!(res, "failed to set window title");

        Ok(())
    }

    pub fn set_resizeable(&self, resizable: bool) -> anyhow::Result<()> {
        let res =
            unsafe { sys::smgn_sdl_window_set_resizable(self.window_ptr.as_ptr(), resizable) };

        anyhow::ensure!(res, "failed to set window resizable flag");

        Ok(())
    }
}

impl Drop for Window<'_> {
    fn drop(&mut self) {
        unsafe { sys::smgn_sdl_window_nuke(self.window_ptr.as_ptr()) };
    }
}

#[derive(Debug)]
pub struct Renderer<'sdl, 'window> {
    renderer_ptr: NonNull<sys::SDL_Renderer>,
    _window: PhantomData<&'window Window<'sdl>>,
}

impl<'sdl, 'window, 'renderer> Renderer<'sdl, 'window> {
    pub fn render_texture(&self, texture: &Texture, position: Vec2f) -> anyhow::Result<()> {
        let res = unsafe {
            sys::smgn_sdl_renderer_render_texture(
                self.renderer_ptr.as_ptr(),
                texture.texture_ptr.as_ptr(),
                position.x,
                position.y,
            )
        };

        anyhow::ensure!(res, "failed to render SDL3 texture");

        Ok(())
    }

    pub fn load_texture_from_file(
        &'renderer self,
        path: &str,
    ) -> anyhow::Result<Texture<'sdl, 'window, 'renderer>> {
        let c_path =
            CString::new(path).context("failed to convert texture file path to C-String")?;

        let Some(texture_ptr) = NonNull::new(unsafe {
            sys::smgn_sdl_load_texture(self.renderer_ptr.as_ptr(), c_path.as_ptr())
        }) else {
            anyhow::bail!("failed to load SDL3 texture from file {path:?}");
        };

        Ok(Texture {
            texture_ptr,
            _renderer: PhantomData,
        })
    }

    pub fn render_start(&self, r: u8, g: u8, b: u8) -> anyhow::Result<()> {
        let res = unsafe { sys::smgn_sdl_renderer_start(self.renderer_ptr.as_ptr(), r, g, b) };

        anyhow::ensure!(res, "failed to start SDL3 rendering");

        Ok(())
    }

    pub fn render_finish(&self) -> anyhow::Result<()> {
        let res = unsafe { sys::smgn_sdl_renderer_finish(self.renderer_ptr.as_ptr()) };

        anyhow::ensure!(res, "failed to finish SDL3 rendering");

        Ok(())
    }

    pub fn set_vsync(&self, vsync: SDL3VSyncType) -> anyhow::Result<()> {
        let vsync_int = match vsync {
            SDL3VSyncType::Disabled => 0,
            SDL3VSyncType::Adaptive => -1,
            SDL3VSyncType::EveryRefresh => 1,
            SDL3VSyncType::EverySecondRefresh => 2,
        };

        let res =
            unsafe { sys::smgn_sdl_renderer_set_vsync(self.renderer_ptr.as_ptr(), vsync_int) };

        anyhow::ensure!(
            res,
            "failed to set SDL3 renderer's VSync parameter to {vsync:?} ({vsync_int})"
        );

        Ok(())
    }

    pub fn get_current_output_size(&self) -> anyhow::Result<Size2i> {
        let mut w = MaybeUninit::uninit();
        let mut h = MaybeUninit::uninit();

        let res = unsafe {
            sys::smgn_sdl_renderer_get_current_output_size(
                self.renderer_ptr.as_ptr(),
                w.as_mut_ptr(),
                h.as_mut_ptr(),
            )
        };

        anyhow::ensure!(res, "failed to get SDL3 renderer's current output size");

        Ok(unsafe {
            Size2i {
                w: w.assume_init(),
                h: h.assume_init(),
            }
        })
    }

    pub fn render_debug_text(&self, x: f32, y: f32, text: &str) -> anyhow::Result<()> {
        let ctext = utils::convert_str_to_cstring(text)
            .context("failed to convert debug text to CString")?;

        let res = unsafe {
            sys::smgn_sdl_renderer_render_debug_text(
                self.renderer_ptr.as_ptr(),
                x,
                y,
                ctext.as_ptr(),
            )
        };

        anyhow::ensure!(res, "failed to render debug text: {text:?}");

        Ok(())
    }

    pub fn set_draw_color(&self, r: u8, g: u8, b: u8, a: u8) -> anyhow::Result<()> {
        let res = unsafe {
            sys::smgn_sdl_renderer_set_draw_color(self.renderer_ptr.as_ptr(), r, g, b, a)
        };

        anyhow::ensure!(
            res,
            "failed to set SDL3 renderer's draw color to {r} {g} {b} {a}"
        );

        Ok(())
    }

    pub fn create_texture_from_surface(
        &self,
        surface: &Surface,
    ) -> anyhow::Result<Texture<'sdl, 'window, 'renderer>> {
        let Some(texture_ptr) = NonNull::new(unsafe {
            sys::smgn_sdl_renderer_create_texture_from_surface(
                self.renderer_ptr.as_ptr(),
                surface.surface_ptr.as_ptr(),
            )
        }) else {
            anyhow::bail!("failed to create SDL3 texture from surface");
        };

        Ok(Texture {
            texture_ptr,
            _renderer: PhantomData,
        })
    }
}

impl Drop for Renderer<'_, '_> {
    fn drop(&mut self) {
        unsafe { sys::smgn_sdl_renderer_nuke(self.renderer_ptr.as_ptr()) };
    }
}

// SHIT code
//
//
//
//
// #[derive(Debug)]
// pub struct SDL3RendererWrapper<'sdl, 'window, 'renderer> {
//     inner: &'renderer mut Renderer<'sdl, 'window>,
//     textures: HashMap<String, Rc<Texture<'sdl, 'window, 'renderer>>>,
// }

// impl<'sdl, 'window, 'renderer> SDL3RendererWrapper<'sdl, 'window, 'renderer> {
//     pub fn new(inner: &'renderer mut Renderer<'sdl, 'window>) -> Self {
//         Self {
//             inner,
//             textures: Default::default(),
//         }
//     }
// }

// impl<'sdl, 'window, 'renderer> SmgnRenderer for SDL3RendererWrapper<'sdl, 'window, 'renderer> {
//     type TextureHandle = Texture<'sdl, 'window, 'renderer>;

//     fn render_start(&mut self, r: u8, g: u8, b: u8) -> anyhow::Result<()> {
//         self.inner.render_start(r, g, b)
//     }

//     fn render_finish(&mut self) -> anyhow::Result<()> {
//         self.inner.render_finish()
//     }

//     fn load_texture_from_file(&mut self, path: &str) -> anyhow::Result<Rc<Self::TextureHandle>> {
//         log::info!("Loading texture: {path}");

//         Ok(match self.textures.entry(path.into()) {
//             Entry::Occupied(occupied_entry) => {
//                 log::info!("Already loaded!");

//                 occupied_entry.get().clone()
//             }
//             Entry::Vacant(vacant_entry) => {
//                 let texture = self.inner.load_texture_from_file(path)?;

//                 let texture_rc = Rc::new(texture);

//                 vacant_entry.insert(texture_rc.clone());

//                 texture_rc
//             }
//         })
//     }

//     fn render_texture(&mut self, texture: &Self::TextureHandle) -> anyhow::Result<()> {
//         self.inner.render_texture(texture)
//     }
// }

#[derive(Debug)]
pub struct SDL3EventProvider<'sdl> {
    _sdl: PhantomData<&'sdl SDL3Wrapper>,
    event_buf: Vec<SmgnEvent>,
}

impl SmgnEventProvider for SDL3EventProvider<'_> {
    fn get_event(&mut self) -> Option<SmgnEvent> {
        if let Some(event) = self.event_buf.pop() {
            Some(event)
        } else {
            loop {
                let mut sdl_event = MaybeUninit::uninit();

                let has_event = unsafe { sys::smgn_sdl_events_poll(sdl_event.as_mut_ptr()) };

                if !has_event {
                    break;
                }

                let sdl_event = unsafe { sdl_event.assume_init() };

                if let Some(smgn_event) = map_sdl_event(sdl_event) {
                    self.event_buf.push(smgn_event);
                }
            }

            self.event_buf.pop()
        }
    }
}

fn map_sdl_event(sdl_event: sys::SDL_Event) -> Option<SmgnEvent> {
    let event_type = unsafe { sdl_event.type_ };

    use sys::SDL_EventType::*;

    match event_type {
        SDL_EVENT_QUIT => Some(SmgnEvent::Quit),
        _other => None,
    }
}

#[derive(Debug)]
pub struct Texture<'sdl, 'window, 'renderer> {
    texture_ptr: NonNull<sys::SDL_Texture>,
    _renderer: PhantomData<&'renderer Renderer<'sdl, 'window>>,
}

impl Drop for Texture<'_, '_, '_> {
    fn drop(&mut self) {
        unsafe { sys::smgn_sdl_renderer_nuke_texture(self.texture_ptr.as_ptr()) };
    }
}
