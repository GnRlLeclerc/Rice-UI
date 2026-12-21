use smithay_client_toolkit::reexports::client::globals::{BindError, GlobalError};
use smithay_client_toolkit::reexports::client::{ConnectError, DispatchError};

pub type Result<T, E = Error> = std::result::Result<T, E>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("failed to connect to the Wayland display: {0}")]
    Connect(#[from] ConnectError),
    #[error("failed to read the Wayland registry: {0}")]
    Registry(#[from] GlobalError),
    #[error("the compositor does not support `{0}`: {1}")]
    MissingGlobal(&'static str, BindError),
    #[error("Wayland protocol error: {0}")]
    Dispatch(#[from] DispatchError),
    #[error("event loop error: {0}")]
    EventLoop(#[from] calloop::Error),
    #[error("failed to create a shared memory pool: {0}")]
    ShmPool(#[from] smithay_client_toolkit::shm::CreatePoolError),
}
