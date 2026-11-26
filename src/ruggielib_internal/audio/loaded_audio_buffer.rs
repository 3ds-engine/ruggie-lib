use std::{ffi::OsStr, fs::File, io::BufReader, path::Path};

use ctru::linear::LinearAllocator;
use lewton::inside_ogg::OggStreamReader;


pub struct LoadedAudioBuffer{
    pub buffer: Vec<i16, LinearAllocator>,
    sample_rate: u32
}

impl LoadedAudioBuffer{
    pub fn new(path: &str) -> Self{
        let path = Path::new(path);
        let file = File::open(path).unwrap();
        let buf_reader = std::io::BufReader::new(file);

        let mut buffer = Vec::new_in(LinearAllocator);

        let mut sample_rate = 0;

        match path.extension().and_then(OsStr::to_str){
            Some("mp3") =>{
                LoadedAudioBuffer::read_mp3(buf_reader, &mut buffer, &mut sample_rate);
            },
            Some("wav") =>{
                LoadedAudioBuffer::read_wav(buf_reader, &mut buffer, &mut sample_rate);
            },
            Some("ogg") =>{
                LoadedAudioBuffer::read_ogg(buf_reader, &mut buffer, &mut sample_rate);
            },
            _ =>{

            }
        }

        LoadedAudioBuffer{
            buffer,
            sample_rate
        }
    }

    fn read_mp3(buf_reader: BufReader<File>, pcm_i16: &mut Vec<i16, LinearAllocator>, sample_rate: &mut u32){
        let mut reader = nanomp3::Reader::<_, i16>::new(buf_reader).unwrap();

        if let Some(sample_count) = reader.total_samples(){
            *sample_rate = reader.sample_rate();

            pcm_i16.resize(sample_count as usize, 0);
            reader.read(pcm_i16);
        }
    }

    fn read_wav(buf_reader: BufReader<File>, pcm_i16: &mut Vec<i16, LinearAllocator>, sample_rate: &mut u32){
        let mut reader = hound::WavReader::new(buf_reader).unwrap();
        *sample_rate = reader.spec().sample_rate;

        let mut samples_iter = reader.samples::<i16>();


        //Fill slice with iter
        for elem in pcm_i16.iter_mut(){
            match samples_iter.next(){
                Some(val) =>{
                    let val = val.unwrap();
                    *elem = val;
                },
                None =>{
                    *elem = 0;
                }
            }
        }
    }

    fn read_ogg(buf_reader: BufReader<File>, buffer: &mut Vec<i16, LinearAllocator>, sample_rate: &mut u32){
        let mut reader = OggStreamReader::new(buf_reader).unwrap();

        *sample_rate = reader.ident_hdr.audio_sample_rate;

        while let Some(packet) = reader.read_dec_packet_itl().unwrap() {
            buffer.extend_from_slice(&packet);
        }
    }

    pub fn get_sample_rate(&self) -> u32{
        self.sample_rate
    }
}

impl Drop for LoadedAudioBuffer{
    fn drop(&mut self) { 
        //Check every ndsp channel to see if any is referencing self buffer, and remove it before deletion
    }
}