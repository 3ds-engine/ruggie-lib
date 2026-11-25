use std::rc::Rc;

use crate::audio::loaded_audio_buffer::LoadedAudioBuffer;

pub struct Sound{
    pub(crate) loaded_audio_buffer: Rc<LoadedAudioBuffer>
}