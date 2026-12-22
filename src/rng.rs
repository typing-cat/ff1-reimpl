//! Small random number source (xorshift); the same seed always plays the same.
pub struct Rng(pub u64);
impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed | 1)
    }
    pub fn clock() -> Rng {
        let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(7, |d| d.as_nanos() as u64);
        Rng::new(t ^ 0x9e37_79b9_7f4a_7c15)
    }
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0.wrapping_mul(0x2545_f491_4f6c_dd1d) >> 16
    }
    /// A whole number from `lo` to `hi`, both included.
    pub fn range(&mut self, lo: i32, hi: i32) -> i32 {
        if hi <= lo {
            return lo;
        }
        lo + (self.next() % (hi - lo + 1) as u64) as i32
    }
    /// Index picked by weight.
    pub fn weighted(&mut self, w: &[i32]) -> usize {
        let sum: i32 = w.iter().sum();
        if sum <= 0 {
            return 0;
        }
        let mut r = self.range(0, sum - 1);
        for (i, &v) in w.iter().enumerate() {
            if r < v {
                return i;
            }
            r -= v;
        }
        0
    }
}
