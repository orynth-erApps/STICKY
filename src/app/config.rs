use std::sync::atomic::{AtomicBool, AtomicU8};

pub(crate) const LOCAL_PORT: u16 = 43650;
pub(crate) const LAN_PORT: u16 = 43651;
pub(crate) const MAX_STICKER_IMAGE_DATA: usize = 1_500_000;
pub(crate) static UI_DARK_THEME: AtomicBool = AtomicBool::new(true);
pub(crate) static LUMA_GLASS_EFFECTS_ENABLED: AtomicBool = AtomicBool::new(true);
pub(crate) static UI_STYLE: AtomicU8 = AtomicU8::new(2);
