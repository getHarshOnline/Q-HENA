//! Which joint operations can a collective resume after a unit restarts?
//! Q-HENA re-exports MONAD, Q-MUON and Reckon for the proposed comparison
//! in `docs/index.md`. HENA supplies the classical design. The quantum
//! swarm, its store and its recovery procedure remain to be implemented.

pub use monad_kernel;
pub use q_muon_kernel;
pub use reckon_kernel;
