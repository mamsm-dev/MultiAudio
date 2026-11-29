//! Delay line between the Windows loopback capture and one output device.
use std::collections::VecDeque;

/// Stereo frames waiting to be played. `target` is the number of frames held back.
pub struct DelayBuffer {
    frames: VecDeque<[f32; 2]>,
    target: usize,
    slack: usize,
    waited: usize,
    playing: bool,
}

impl DelayBuffer {
    pub fn new(target: usize, slack: usize) -> Self {
        Self { frames: VecDeque::new(), target, slack, waited: 0, playing: false }
    }

    pub fn set_target(&mut self, target: usize) {
        if target > self.target {
            // Hold playback until the longer delay has built up.
            self.playing = false;
            self.waited = 0;
        }
        self.target = target;
    }

    pub fn push(&mut self, frame: [f32; 2]) {
        self.frames.push_back(frame);
        // Drop the oldest audio if the output clock falls behind, or the delay was shortened.
        if self.frames.len() > self.target + self.slack {
            while self.frames.len() > self.target {
                self.frames.pop_front();
            }
        }
    }

    /// Next frame to play, or None for silence.
    pub fn pop(&mut self) -> Option<[f32; 2]> {
        if !self.playing {
            if self.frames.is_empty() {
                return None;
            }
            // Waiting by time as well lets sounds shorter than the delay still play.
            self.waited += 1;
            if self.frames.len() < self.target && self.waited <= self.target {
                return None;
            }
            self.playing = true;
        }
        let frame = self.frames.pop_front();
        if frame.is_none() {
            self.playing = false;
            self.waited = 0;
        }
        frame
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn holds_audio_until_the_delay_has_built_up() {
        let mut b = DelayBuffer::new(3, 10);
        b.push([1.0; 2]);
        assert_eq!(b.pop(), None);
        b.push([2.0; 2]);
        b.push([3.0; 2]);
        assert_eq!(b.pop(), Some([1.0; 2]));
    }

    #[test]
    fn a_short_sound_still_plays() {
        let mut b = DelayBuffer::new(3, 10);
        b.push([1.0; 2]);
        let out: Vec<_> = (0..5).filter_map(|_| b.pop()).collect();
        assert_eq!(out, vec![[1.0; 2]]);
    }

    #[test]
    fn trims_when_too_full() {
        let mut b = DelayBuffer::new(2, 2);
        for i in 0..5 {
            b.push([i as f32; 2]);
        }
        assert_eq!(b.pop(), Some([3.0; 2]));
    }
}
