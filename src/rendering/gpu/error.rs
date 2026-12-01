use winit::error::{EventLoopError, OsError};

#[derive(Debug)]
pub enum Error {
    EventLoop(EventLoopError),
    Window(OsError),
    Adapter(wgpu::RequestAdapterError),
    Backend,
    Device(wgpu::RequestDeviceError),
    Surface(wgpu::CreateSurfaceError),
    Format,
    Config,
    Validation(wgpu::Error),
}

impl From<EventLoopError> for Error {
    #[inline]
    fn from(error: EventLoopError) -> Self {
        Self::EventLoop(error)
    }
}

impl From<OsError> for Error {
    #[inline]
    fn from(error: OsError) -> Self {
        Self::Window(error)
    }
}

impl From<wgpu::RequestAdapterError> for Error {
    #[inline]
    fn from(error: wgpu::RequestAdapterError) -> Self {
        Self::Adapter(error)
    }
}

impl From<wgpu::RequestDeviceError> for Error {
    #[inline]
    fn from(error: wgpu::RequestDeviceError) -> Self {
        Self::Device(error)
    }
}

impl From<wgpu::CreateSurfaceError> for Error {
    #[inline]
    fn from(error: wgpu::CreateSurfaceError) -> Self {
        Self::Surface(error)
    }
}

impl From<wgpu::Error> for Error {
    #[inline]
    fn from(error: wgpu::Error) -> Self {
        Self::Validation(error)
    }
}
