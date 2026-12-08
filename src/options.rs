use crate::http::Transport;
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

pub const DEFAULT_TUNNEL: &str = "socks5h://127.0.0.1:1080";
pub const DEFAULT_WAIT: Duration = Duration::from_secs(20);
pub const DEFAULT_ROUNDS: usize = 3;

#[derive(Clone)]
pub struct Options {
  pub url: String,
  pub wait: Duration,
  pub machine: Option<PathBuf>,
  pub proxy: Option<String>,
  pub v8_flags: Option<String>,
  pub seed: Option<u64>,
  pub country: Option<String>,
  pub detect_country: bool,
  pub synthetic: bool,
  pub allow_gpu_swap: bool,
  pub transport: Option<Arc<dyn Transport>>,
  pub max_rounds: usize,
}

impl fmt::Debug for Options {
  fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
    out.debug_struct("Options")
      .field("url", &self.url)
      .field("wait", &self.wait)
      .field("machine", &self.machine)
      .field("proxy", &self.proxy)
      .field("v8_flags", &self.v8_flags)
      .field("seed", &self.seed)
      .field("country", &self.country)
      .field("detect_country", &self.detect_country)
      .field("synthetic", &self.synthetic)
      .field("allow_gpu_swap", &self.allow_gpu_swap)
      .field("max_rounds", &self.max_rounds)
      .field("transport", &self.transport.is_some())
      .finish()
  }
}

impl Options {
  pub fn new(url: impl Into<String>) -> Self {
    Options { url: url.into(), wait: DEFAULT_WAIT, machine: None, proxy: None, v8_flags: None, seed: None, country: None, detect_country: false, synthetic: false, allow_gpu_swap: false, transport: None, max_rounds: DEFAULT_ROUNDS }
  }

  pub fn with_wait(mut self, wait: Duration) -> Self {
    self.wait = wait;
    self
  }

  pub fn with_machine(mut self, directory: impl AsRef<Path>) -> Self {
    self.machine = Some(directory.as_ref().to_path_buf());
    self
  }

  pub fn with_proxy(mut self, proxy: impl Into<String>) -> Self {
    self.proxy = Some(proxy.into());
    self
  }

  pub fn with_tunnel(self) -> Self {
    self.with_proxy(DEFAULT_TUNNEL)
  }

  pub fn with_v8_flags(mut self, flags: impl Into<String>) -> Self {
    self.v8_flags = Some(flags.into());
    self
  }

  pub fn with_seed(mut self, seed: u64) -> Self {
    self.seed = Some(seed);
    self
  }

  pub fn with_country(mut self, country: impl Into<String>) -> Self {
    self.country = Some(country.into());
    self
  }

  pub fn with_detected_country(mut self) -> Self {
    self.detect_country = true;
    self
  }

  pub fn with_synthetic_identity(mut self) -> Self {
    self.synthetic = true;
    self
  }

  pub fn with_max_rounds(mut self, rounds: usize) -> Self {
    self.max_rounds = rounds.max(1);
    self
  }

  pub fn with_transport(mut self, transport: Arc<dyn Transport>) -> Self {
    self.transport = Some(transport);
    self
  }

  pub fn with_unsafe_gpu(mut self) -> Self {
    self.synthetic = true;
    self.allow_gpu_swap = true;
    self
  }
}
