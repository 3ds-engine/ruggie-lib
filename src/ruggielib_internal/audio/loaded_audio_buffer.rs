use std::{ffi::OsStr, fs::File, io::BufReader, path::Path};

use ctru::linear::LinearAllocator;
use ctru_sys;
use lewton::inside_ogg::OggStreamReader;
use nanomp3::Channels::{Mono, Stereo};

use crate::audio::{errors::SoundError, loaded_audio_buffer::AudioFormat::{PCM16Mono, PCM16Stereo}};

//From ctru-rs's implementation
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum AudioFormat {
    /// PCM 8bit single-channel.
    PCM8Mono = ctru_sys::NDSP_FORMAT_MONO_PCM8,
    /// PCM 16bit single-channel.
    PCM16Mono = ctru_sys::NDSP_FORMAT_MONO_PCM16,
    /// PCM 8bit interleaved dual-channel.
    PCM8Stereo = ctru_sys::NDSP_FORMAT_STEREO_PCM8,
    /// PCM 16bit interleaved dual-channel.
    PCM16Stereo = ctru_sys::NDSP_FORMAT_STEREO_PCM16,
}

pub struct LoadedAudioBuffer{
    pub buffer: Vec<i16, LinearAllocator>,
    sample_rate: u32,
    audio_format: AudioFormat
}

impl LoadedAudioBuffer{
    pub fn new(path: &str) -> Result<Self, SoundError>{
        let path = Path::new(path);
        let file = File::open(path).map_err(|_| SoundError::FileNotFound)?;
        let buf_reader = std::io::BufReader::new(file);

        let mut buffer = Vec::new_in(LinearAllocator);

        let mut sample_rate = 0;

        let mut audio_format = AudioFormat::PCM8Mono;

        match path.extension().and_then(OsStr::to_str){
            Some("mp3") =>{
                LoadedAudioBuffer::read_mp3(buf_reader, &mut buffer, &mut sample_rate, &mut audio_format)?;
            },
            Some("wav") =>{
                LoadedAudioBuffer::read_wav(buf_reader, &mut buffer, &mut sample_rate, &mut audio_format)?;
            },
            Some("ogg") =>{
                LoadedAudioBuffer::read_ogg(buf_reader, &mut buffer, &mut sample_rate, &mut audio_format)?;
            },
            _ =>{

            }
        }

        Ok(LoadedAudioBuffer{
            buffer,
            sample_rate,
            audio_format
        })
    }

    fn read_mp3(buf_reader: BufReader<File>, pcm_i16: &mut Vec<i16, LinearAllocator>, sample_rate: &mut u32, audio_format: &mut AudioFormat) -> Result<(), SoundError>{
        let mut reader = nanomp3::Reader::<_, i16>::new(buf_reader).map_err(|_| SoundError::Mp3SoundLoad)?;

        if let Some(sample_count) = reader.total_samples(){
            *sample_rate = reader.sample_rate();

            match reader.channels(){
                Some(Mono) =>{
                    *audio_format = AudioFormat::PCM16Mono
                },
                Some(Stereo) =>{
                    *audio_format = AudioFormat::PCM16Stereo
                },
                _ =>{
                    //Bad format
                    *audio_format = AudioFormat::PCM8Mono
                }
            }

            pcm_i16.resize(sample_count as usize, 0);
            reader.read(pcm_i16).map_err(|_| SoundError::Mp3SoundLoad)?;
        }

        Ok(())
    }

    fn read_wav(buf_reader: BufReader<File>, pcm_i16: &mut Vec<i16, LinearAllocator>, sample_rate: &mut u32, audio_format: &mut AudioFormat)-> Result<(), SoundError>{
        let mut reader = hound::WavReader::new(buf_reader).map_err(|_| SoundError::WavSoundLoad)?;
        *sample_rate = reader.spec().sample_rate;

        
        match reader.spec().channels{
            1 =>{
                *audio_format = PCM16Mono
            },
            2=>{
                *audio_format = PCM16Stereo
            },
            _ =>{
                //Bad format
                *audio_format = AudioFormat::PCM8Mono
            }
        };
        
        let mut samples_iter = reader.samples::<i16>();
        //Fill slice with iter
        for elem in pcm_i16.iter_mut(){
            match samples_iter.next(){
                Some(val) =>{
                    let val = val.map_err(|_| SoundError::WavSoundLoad)?;
                    *elem = val;
                },
                None =>{
                    *elem = 0;
                }
            }
        }

        Ok(())
    }

    fn read_ogg(buf_reader: BufReader<File>, buffer: &mut Vec<i16, LinearAllocator>, sample_rate: &mut u32, audio_format: &mut AudioFormat)-> Result<(), SoundError>{
        let mut reader = OggStreamReader::new(buf_reader).map_err(|_|SoundError::OggSoundLoad)?;

        *sample_rate = reader.ident_hdr.audio_sample_rate;

        match reader.ident_hdr.audio_channels{
            1 =>{
                *audio_format = PCM16Mono
            },
            2=>{
                *audio_format = PCM16Stereo
            },
            _ =>{
                //Bad format
                *audio_format = AudioFormat::PCM8Mono
            }
        };

        while let Some(packet) = reader.read_dec_packet_itl().map_err(|_| SoundError::OggSoundLoad)? {
            buffer.extend_from_slice(&packet);
        }

        Ok(())
    }

    pub fn get_sample_rate(&self) -> u32{
        self.sample_rate
    }

    pub fn get_audio_format(&self) ->AudioFormat{
        self.audio_format
    }
}

impl Drop for LoadedAudioBuffer{
    fn drop(&mut self) { 
        //Check every ndsp channel to see if any is referencing self buffer, and remove it before deletion
    }
}