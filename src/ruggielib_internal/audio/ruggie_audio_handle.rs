use std::{collections::HashMap, ffi::CString, os::raw::c_void, ptr::null_mut, rc::{Rc, Weak}};

use ctru_sys::{DSP_FlushDataCache, R_SUCCEEDED, ndspChnSetFormat, ndspChnSetRate, ndspChnWaveBufAdd};
use opendsp_sys::*;

use crate::audio::{errors::{AudioInitializationError, SoundError, StreamedSoundError}, loaded_audio_buffer::LoadedAudioBuffer, sound::Sound, streamed_sound::StreamedSound};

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
const STREAMING_CHANNELS: u32 = 0xFF0000;

pub struct RuggieAudioHandle{
    loaded_audios: HashMap<String, Weak<LoadedAudioBuffer>>,
    channel_waves: [ctru_sys::ndspWaveBuf; PRELOADED_CHANNELS],

    sfx_index: usize
}

impl RuggieAudioHandle{
    pub fn new() -> std::result::Result<Self, AudioInitializationError>{
        unsafe{
            let mut res = opendspInit();

            if !R_SUCCEEDED(res){
                return Err(AudioInitializationError::Initialization)
            }

            //Initialize all 24 channels
            res = opendspAudioInit(STREAMING_CHANNELS);

            if !R_SUCCEEDED(res){
                return Err(AudioInitializationError::Initialization)
            }
        }
        Ok(RuggieAudioHandle { 
            loaded_audios: HashMap::new(),
            channel_waves: [ctru_sys::ndspWaveBuf::default(); PRELOADED_CHANNELS],
            sfx_index: 0
        })
    }

    pub fn load_streamed_sound(&self, path: &str) -> std::result::Result<StreamedSound, StreamedSoundError>{
        let mut music: *mut opendspAudioStream = null_mut();
        let config = OPENDSP_INITIAL_AUDIO_CONFIG;
        let c_path = CString::new(path).map_err(|_| StreamedSoundError::FileNotFound)?;

        unsafe{
            let res = opendspAudioOpen(&mut music, c_path.as_ptr(), &config);
            if !R_SUCCEEDED(res) || music == null_mut(){ return Err(StreamedSoundError::FileNotFound)}

        }

        Ok(StreamedSound::new(music))
    }
    
    pub fn play_streamed_sound(&mut self, streamed_sound: &StreamedSound, loop_sound: bool) -> std::result::Result<(), StreamedSoundError>{
        unsafe{
            if self.is_paused(streamed_sound){
                let res = opendspAudioResume(streamed_sound.music);
                if !R_SUCCEEDED(res){ return Err(StreamedSoundError::Play)}
            }
            else{
                let mut res = opendspAudioPlay(streamed_sound.music);
                if !R_SUCCEEDED(res){ return Err(StreamedSoundError::Play)}
                res = opendspAudioSetLoop(streamed_sound.music, loop_sound);
                if !R_SUCCEEDED(res){ return Err(StreamedSoundError::Play)}
            }

        }
        Ok(())
    }

    pub fn pause_streamed_sound(&mut self, streamed_sound: &StreamedSound) -> std::result::Result<(), StreamedSoundError> {
        unsafe{
            let res = opendspAudioPause(streamed_sound.music);
            if !R_SUCCEEDED(res){ return Err(StreamedSoundError::Pause)}
        }
        Ok(())
    }

    pub fn is_paused(&self, streamed_sound: &StreamedSound) -> bool {
        unsafe{
            let state = opendspAudioGetState(streamed_sound.music);
            return state == opendspAudioState_OPENDSP_AUDIO_PAUSED
        }
    }

    pub fn load_sound(&mut self, path: &str) -> std::result::Result<Sound, SoundError>{
        //If sound was loaded and points to existing data, return an rc
        if let Some(weak_ptr) = self.loaded_audios.get(path) {
            if let Some(rc_ptr) = weak_ptr.upgrade(){
                return Ok(Sound { loaded_audio_buffer: rc_ptr })
            }
        }

        //Else, create the data and return an rc
        let rc_ptr = Rc::new(LoadedAudioBuffer::new(path)?);

        self.loaded_audios.insert(path.to_string(), Rc::downgrade(&rc_ptr));

        Ok(Sound{loaded_audio_buffer: rc_ptr})
    }

    pub fn play_sound(&mut self, sound: &Sound){

        //Get channel index for this sound
        let channel_index = self.request_index();
        //Overwrite channel_waves[index] with the sound.loaded_buffer information

        let address = ctru_sys::tag_ndspWaveBuf__bindgen_ty_1 {
            data_vaddr: sound.loaded_audio_buffer.buffer.as_ptr().cast(),
        };

        let raw_data = ctru_sys::ndspWaveBuf {
            __bindgen_anon_1: address, // Buffer data virtual address
            nsamples: sound.loaded_audio_buffer.buffer.len() as u32,
            adpcm_data: std::ptr::null_mut(),
            offset: 0,
            looping: false,
            // The ones after this point aren't supposed to be setup by the user
            status: 0,
            sequence_id: 0,
            next: std::ptr::null_mut(),
        };
        self.channel_waves[channel_index] = raw_data;

        //Append that channel into ndsp
        
        unsafe{
            ndspChnSetRate(channel_index as i32, sound.loaded_audio_buffer.get_sample_rate() as f32);
            ndspChnSetFormat(channel_index as i32, sound.loaded_audio_buffer.get_audio_format() as u16);

            DSP_FlushDataCache(sound.loaded_audio_buffer.buffer.as_ptr() as *mut c_void, sound.loaded_audio_buffer.buffer.len() as u32);
            ndspChnWaveBufAdd(channel_index as i32, &mut self.channel_waves[channel_index]);
        }


    }

    fn request_index(&mut self) -> usize{
        let res = self.sfx_index;
        self.sfx_index += 1;
        if self.sfx_index == PRELOADED_CHANNELS{
            self.sfx_index = 0;
        }
        res
    }
}

impl Drop for RuggieAudioHandle{
    fn drop(&mut self) {
        unsafe{
            opendspExit();
        }
    }
}