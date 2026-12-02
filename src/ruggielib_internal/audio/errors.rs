use thiserror::Error;

#[derive(Error, Debug)]
pub enum AudioInitializationError {
    #[error("Could not initialize OpenDSP")]
    Initialization,
}

#[derive(Error, Debug)]
pub enum SoundError {
    #[error("Could not load MP3 sound")]
    Mp3SoundLoad,
    #[error("Could not load Wav sound")]
    WavSoundLoad,
    #[error("Could not load Ogg sound")]
    OggSoundLoad,
    #[error("File not found")]
    FileNotFound
}

#[derive(Error, Debug)]
pub enum StreamedSoundError {
    #[error("File not found")]
    FileNotFound,
    #[error("Could not play sound")]
    Play,
    #[error("Could not pause sound")]
    Pause,
}