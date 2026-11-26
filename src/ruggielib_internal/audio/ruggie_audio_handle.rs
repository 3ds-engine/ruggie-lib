use std::{collections::HashMap, ffi::CString, ops::DerefMut, ptr::null_mut, rc::{Rc, Weak}};

use ctru_sys::R_SUCCEEDED;
use opendsp_sys::*;

use crate::audio::{errors::RuggieAudioHandleError, loaded_audio_buffer::LoadedAudioBuffer, sound::Sound, streamed_sound::StreamedSound};

const OPENDSP_INITIAL_AUDIO_CONFIG: opendspAudioConfig = opendspAudioConfig{
    struct_size: std::mem::size_of::<opendspAudioConfig>() as u32,
    channel: OPENDSP_AUDIO_CHANNEL_AUTO, 
    buffer_count: 0, 
    buffer_frames: 0, 
    aac_backend: OPENDSP_AAC_BACKEND_ARM11, 
    flags: 0
};

//From 0 to 15
const PRELOADED_CHANNELS: usize = 16;
//From 16 to 23
const STREAMING_CHANNELS: u32 = 0xFF000000;

pub struct RuggieAudioHandle{
    loaded_audios: HashMap<String, Weak<LoadedAudioBuffer>>,
    channel_waves: [ctru_sys::ndspWaveBuf; PRELOADED_CHANNELS]
}

impl RuggieAudioHandle{
    pub fn new() -> std::result::Result<Self, RuggieAudioHandleError>{
        unsafe{
            let mut res = opendspInit();

            if !R_SUCCEEDED(res){
                return Err(RuggieAudioHandleError::Initialization)
            }

            //Initialize all 24 channels
            res = opendspAudioInit(STREAMING_CHANNELS);

            if !R_SUCCEEDED(res){
                return Err(RuggieAudioHandleError::Initialization)
            }
        }
        Ok(RuggieAudioHandle { 
            loaded_audios: HashMap::new(),
            channel_waves: [ctru_sys::ndspWaveBuf::default(); PRELOADED_CHANNELS]
        })
    }

    pub fn load_streamed_sound(&self, path: &str) -> std::result::Result<StreamedSound, ()>{
        let mut music: *mut opendspAudioStream = null_mut();
        let config = OPENDSP_INITIAL_AUDIO_CONFIG;
        let c_path = CString::new(path).map_err(|_| ())?;

        unsafe{
            let res = opendspAudioOpen(&mut music, c_path.as_ptr(), &config);
            if !R_SUCCEEDED(res) || music == null_mut(){ return Err(())}

        }

        Ok(StreamedSound::new(music))
    }
    
    pub fn play_streamed_sound(&mut self, streamed_sound: &StreamedSound) -> std::result::Result<(), ()>{
        unsafe{
            if self.is_paused(streamed_sound){
                let res = opendspAudioResume(streamed_sound.music);
                if !R_SUCCEEDED(res){ return Err(())}
            }
            else{
                let res = opendspAudioPlay(streamed_sound.music);
                if !R_SUCCEEDED(res){ return Err(())}
            }

        }
        Ok(())
    }

    pub fn pause_streamed_sound(&mut self, streamed_sound: &StreamedSound) -> std::result::Result<(), ()> {
        unsafe{
            let res = opendspAudioPause(streamed_sound.music);
            if !R_SUCCEEDED(res){ return Err(())}
        }
        Ok(())
    }

    pub fn is_paused(&self, streamed_sound: &StreamedSound) -> bool {
        unsafe{
            let state = opendspAudioGetState(streamed_sound.music);
            return state == opendspAudioState_OPENDSP_AUDIO_PAUSED
        }
    }

    pub fn load_sound(&mut self, path: &str) -> Sound{
        //If sound was loaded and points to existing data, return an rc
        if let Some(weak_ptr) = self.loaded_audios.get(path) {
            if let Some(rc_ptr) = weak_ptr.upgrade(){
                return Sound { loaded_audio_buffer: rc_ptr }
            }
        }

        //Else, create the data and return an rc
        let rc_ptr = Rc::new(LoadedAudioBuffer::new(path));

        self.loaded_audios.insert(path.to_string(), Rc::downgrade(&rc_ptr));

        Sound{loaded_audio_buffer: rc_ptr}
    }

    pub fn play_sound(&mut self, sound: &Sound){

        /*
        -> Get channel index for this sound
        -> Overwrite channel_waves[index] with the sound.loaded_buffer information
        -> Append that channel into ndsp
        */

    }
}

impl Drop for RuggieAudioHandle{
    fn drop(&mut self) {
        unsafe{
            opendspExit();
        }
    }
}