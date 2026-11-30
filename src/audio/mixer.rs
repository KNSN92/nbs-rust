use std::mem;

use wide::f32x16;

use crate::audio::{AudioBuffer, Frame, SampleRate, note_audio::NoteAudio};

#[derive(Debug)]
struct PlayingNoteAudio {
    audio: AudioBuffer,
    multiplier: f32x16,
    pos: usize,
}

impl PlayingNoteAudio {
    pub fn new(audio: NoteAudio) -> Self {
        let (frames, multiplier) = audio.into_parts();
        PlayingNoteAudio {
            audio: frames,
            multiplier,
            pos: 0,
        }
    }

    #[inline(always)]
    pub(crate) fn next_chunk_simd(&mut self) -> Option<f32x16> {
        self.audio.get_chunk_simd(self.pos).map(|chunk| {
            self.pos += 8;
            chunk * self.multiplier
        })
    }
}

#[derive(Debug)]
pub struct NoteAudioMixer {
    note_audios: Vec<PlayingNoteAudio>,
    sample_rate: SampleRate,
    volume: f32x16,
    chunk: [Frame; 8],
    pos: usize,
}

impl NoteAudioMixer {
    pub fn new(sample_rate: SampleRate) -> Self {
        Self {
            note_audios: Vec::new(),
            sample_rate,
            volume: f32x16::ONE,
            chunk: [[0.0, 0.0]; 8],
            pos: 0,
        }
    }

    pub fn mix_note(&mut self, audio: NoteAudio) -> Result<(), NoteAudio> {
        if audio.sample_rate() != self.sample_rate {
            return Err(audio);
        }
        self.note_audios.push(PlayingNoteAudio::new(audio));
        Ok(())
    }

    pub fn mixed_notes(&self) -> usize {
        self.note_audios.len()
    }

    pub fn is_empty(&self) -> bool {
        self.note_audios.is_empty()
    }

    pub fn set_volume(&mut self, volume: f32) {
        self.volume = f32x16::new([volume; 16]);
    }

    pub fn next_chunk(&mut self) -> [Frame; 8] {
        let mut chunk_acc = f32x16::ZERO;
        let mut i = 0;
        while i < self.note_audios.len() {
            if let Some(chunk) = self.note_audios[i].next_chunk_simd() {
                chunk_acc += chunk;
                i += 1;
            } else {
                self.note_audios.swap_remove(i);
            }
        }
        chunk_acc *= self.volume;
        let chunk = unsafe { mem::transmute(chunk_acc) }; // Transmute the f32x16([f32; 16]) back to [[f32; 2]; 8]
        chunk
    }

    pub fn next_frame(&mut self) -> Frame {
        if self.pos >= 8 {
            self.chunk = self.next_chunk();
            self.pos = 0;
        }
        let frame = self.chunk[self.pos];
        self.pos += 1;
        frame
    }

    pub fn fill_buffer(&mut self, buf: &mut [Frame]) {
        let mut i = 0;
        while i < buf.len() {
            let remaining = buf.len() - i;
            if self.pos < 8 || remaining < 8 {
                buf[i] = self.next_frame();
                i += 1;
            } else {
                let chunk = self.next_chunk();
                buf[i..i + 8].copy_from_slice(&chunk);
                i += 8;
            }
        }
    }
}
