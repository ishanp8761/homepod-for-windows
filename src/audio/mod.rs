pub mod converter;
pub mod drc;
pub mod dsp;
pub mod ducking;
pub mod encoder;
pub mod jitter;
pub mod per_app;
pub mod resampler;
pub mod ring_buffer;
pub mod source;
pub mod spatial;
pub mod standby;
pub mod test_tone;
pub mod wasapi;

pub const RAOP_FRAMES_PER_PACKET: usize = 352;
pub const STEREO_CHANNELS: usize = 2;
