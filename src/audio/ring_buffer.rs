use std::cell::UnsafeCell;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;

struct RingInner {
    buf: Box<[UnsafeCell<f32>]>,
    mask: usize,
    capacity: usize,
    head: AtomicUsize,
    tail: AtomicUsize,
    overruns: AtomicU64,
    underruns: AtomicU64,
}

unsafe impl Sync for RingInner {}

pub struct AudioRingProducer {
    inner: Arc<RingInner>,
}

pub struct AudioRingConsumer {
    inner: Arc<RingInner>,
}

pub fn audio_ring_buffer(min_samples: usize) -> (AudioRingProducer, AudioRingConsumer) {
    let capacity = min_samples.clamp(64, 1 << 22).next_power_of_two();
    let mut vec = Vec::with_capacity(capacity);
    vec.resize_with(capacity, || UnsafeCell::new(0.0f32));
    let inner = Arc::new(RingInner {
        buf: vec.into_boxed_slice(),
        mask: capacity - 1,
        capacity,
        head: AtomicUsize::new(0),
        tail: AtomicUsize::new(0),
        overruns: AtomicU64::new(0),
        underruns: AtomicU64::new(0),
    });
    (
        AudioRingProducer {
            inner: Arc::clone(&inner),
        },
        AudioRingConsumer { inner },
    )
}

impl AudioRingProducer {
    pub fn capacity(&self) -> usize {
        self.inner.capacity
    }

    pub fn push_slice(&self, samples: &[f32]) -> usize {
        let head = self.inner.head.load(Ordering::Relaxed);
        let tail = self.inner.tail.load(Ordering::Acquire);
        let free = self.inner.capacity.saturating_sub(head.wrapping_sub(tail));
        let to_write = samples.len().min(free);

        if to_write < samples.len() {
            self.inner
                .overruns
                .fetch_add((samples.len() - to_write) as u64, Ordering::Relaxed);
        }
        if to_write == 0 {
            return 0;
        }

        let start = head & self.inner.mask;
        let first_len = to_write.min(self.inner.capacity - start);
        let second_len = to_write - first_len;

        // SAFETY: SPSC guarantees only the producer writes to `[head..head+to_write)`.
        // `UnsafeCell<f32>` has the exact same memory layout as `f32`.
        unsafe {
            let base = self.inner.buf.as_ptr() as *mut f32;
            std::ptr::copy_nonoverlapping(samples.as_ptr(), base.add(start), first_len);
            if second_len > 0 {
                std::ptr::copy_nonoverlapping(samples.as_ptr().add(first_len), base, second_len);
            }
        }

        self.inner
            .head
            .store(head.wrapping_add(to_write), Ordering::Release);
        to_write
    }

    pub fn overruns(&self) -> u64 {
        self.inner.overruns.load(Ordering::Relaxed)
    }
}

impl AudioRingConsumer {
    pub fn available_read(&self) -> usize {
        let head = self.inner.head.load(Ordering::Acquire);
        let tail = self.inner.tail.load(Ordering::Relaxed);
        head.wrapping_sub(tail)
    }

    pub fn pop_slice(&self, out: &mut [f32]) -> usize {
        let head = self.inner.head.load(Ordering::Acquire);
        let tail = self.inner.tail.load(Ordering::Relaxed);
        let avail = head.wrapping_sub(tail);
        let to_read = out.len().min(avail);

        if to_read < out.len() {
            self.inner
                .underruns
                .fetch_add((out.len() - to_read) as u64, Ordering::Relaxed);
        }
        if to_read == 0 {
            return 0;
        }

        let start = tail & self.inner.mask;
        let first_len = to_read.min(self.inner.capacity - start);
        let second_len = to_read - first_len;

        // SAFETY: Acquire on `head` synchronizes with the producer's Release store;
        // `[tail..tail+to_read)` is exclusively read by the consumer.
        unsafe {
            let base = self.inner.buf.as_ptr() as *const f32;
            std::ptr::copy_nonoverlapping(base.add(start), out.as_mut_ptr(), first_len);
            if second_len > 0 {
                std::ptr::copy_nonoverlapping(base, out.as_mut_ptr().add(first_len), second_len);
            }
        }

        self.inner
            .tail
            .store(tail.wrapping_add(to_read), Ordering::Release);
        to_read
    }

    pub fn skip(&self, count: usize) -> usize {
        let head = self.inner.head.load(Ordering::Acquire);
        let tail = self.inner.tail.load(Ordering::Relaxed);
        let avail = head.wrapping_sub(tail);
        let skipped = count.min(avail);
        self.inner
            .tail
            .store(tail.wrapping_add(skipped), Ordering::Release);
        skipped
    }

    pub fn clear(&self) {
        let head = self.inner.head.load(Ordering::Acquire);
        self.inner.tail.store(head, Ordering::Release);
    }

    pub fn overruns(&self) -> u64 {
        self.inner.overruns.load(Ordering::Relaxed)
    }

    pub fn underruns(&self) -> u64 {
        self.inner.underruns.load(Ordering::Relaxed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn push_pop_wraparound_and_counters() {
        let (prod, cons) = audio_ring_buffer(64);
        assert_eq!(prod.capacity(), 64);

        let input: Vec<f32> = (0..48).map(|i| i as f32).collect();
        assert_eq!(prod.push_slice(&input), 48);
        assert_eq!(cons.available_read(), 48);

        let mut out = vec![0.0f32; 32];
        assert_eq!(cons.pop_slice(&mut out), 32);
        assert_eq!(out[0], 0.0);
        assert_eq!(out[31], 31.0);

        let input2: Vec<f32> = (100..148).map(|i| i as f32).collect();
        assert_eq!(prod.push_slice(&input2), 48);

        let overflow = [1.0f32; 8];
        assert_eq!(prod.push_slice(&overflow), 0);
        assert_eq!(prod.overruns(), 8);

        let mut out2 = vec![0.0f32; 64];
        assert_eq!(cons.pop_slice(&mut out2), 64);
        assert_eq!(out2[0], 32.0);
        assert_eq!(out2[15], 47.0);
        assert_eq!(out2[16], 100.0);
        assert_eq!(out2[63], 147.0);
    }

    #[test]
    fn underrun_counted_when_empty() {
        let (_prod, cons) = audio_ring_buffer(64);
        let mut out = [0.0f32; 16];
        assert_eq!(cons.pop_slice(&mut out), 0);
        assert_eq!(cons.underruns(), 16);
    }

    #[test]
    fn skip_discards_oldest_samples_only() {
        let (prod, cons) = audio_ring_buffer(64);
        let input: Vec<f32> = (0..10).map(|i| i as f32).collect();
        prod.push_slice(&input);
        assert_eq!(cons.skip(4), 4);
        assert_eq!(cons.available_read(), 6);
        let mut out = [0.0f32; 6];
        assert_eq!(cons.pop_slice(&mut out), 6);
        assert_eq!(out[0], 4.0);
        assert_eq!(out[5], 9.0);
    }

    #[test]
    fn multi_wraparound_bulk_copy_preserves_exact_order() {
        let (prod, cons) = audio_ring_buffer(64);
        let mut next_write = 0u32;
        let mut next_read = 0u32;
        let mut scratch = [0.0f32; 23];

        for _ in 0..40 {
            let chunk: Vec<f32> = (0..23)
                .map(|_| {
                    let v = next_write as f32;
                    next_write += 1;
                    v
                })
                .collect();
            assert_eq!(prod.push_slice(&chunk), 23);
            assert_eq!(cons.pop_slice(&mut scratch), 23);
            for &sample in &scratch {
                assert_eq!(sample, next_read as f32);
                next_read += 1;
            }
        }
        assert_eq!(cons.available_read(), 0);
        assert_eq!(prod.overruns(), 0);
        assert_eq!(cons.underruns(), 0);
    }
}
