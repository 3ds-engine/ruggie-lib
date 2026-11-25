use ctru::linear::LinearAllocator;


pub struct LoadedAudioBuffer{
    pub buffer: Vec<u8, LinearAllocator>
}

impl Drop for LoadedAudioBuffer{
    fn drop(&mut self) { 
        //Check every ndsp channel to see if any is referencing self buffer, and remove it before deletion
    }
}