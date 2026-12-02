use crate::{RuggieLib, audio::{errors::{SoundError, StreamedSoundError}, sound::Sound, streamed_sound::StreamedSound}};

pub mod ruggie_audio_handle;
pub mod sound;
pub mod streamed_sound;
pub mod errors;
pub mod loaded_audio_buffer;

impl RuggieLib{

    
    pub fn load_streamed_sound(&mut self, path: &str) -> Result<StreamedSound, StreamedSoundError>{
        self.audio_handler.load_streamed_sound(path)
    }

    pub fn play_streamed_sound(&mut self, streamed_sound: &StreamedSound, loop_sound: bool) -> Result<(), StreamedSoundError>{
        self.audio_handler.play_streamed_sound(streamed_sound, loop_sound)
    }

    pub fn pause_streamed_sound(&mut self, streamed_sound: &StreamedSound) -> Result<(), StreamedSoundError>{
        self.audio_handler.pause_streamed_sound(streamed_sound)
    }

    pub fn is_sound_paused(&self, streamed_sound: &StreamedSound) -> bool{
        self.audio_handler.is_paused(streamed_sound)
    }

    pub fn load_sound(&mut self, path: &str) -> Result<Sound, SoundError>{
        self.audio_handler.load_sound(path)
    }

    pub fn play_sound(&mut self, sound: &Sound){
        self.audio_handler.play_sound(sound);
    }
}