//! smithay-client-toolkit handler implementations for [`AppState`].

mod compositor;
mod globals;
mod keyboard;
mod layer_shell;
mod pointer;
mod seat;

use crate::state::AppState;

smithay_client_toolkit::delegate_dispatch2!(AppState);
smithay_client_toolkit::delegate_registry!(AppState);
