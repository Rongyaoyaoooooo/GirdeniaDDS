//! Phase correction for the measured 60.08 Hz RG DDS panel, in microseconds.
const PERIOD: i64 = 16_644;
const HALF: i64 = PERIOD / 2;

pub(crate) fn correction(target: i64, predicted: i64) -> i64 {
    let error = (target - predicted + HALF).rem_euclid(PERIOD) - HALF;
    error.clamp(-500, 500)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_across_refresh() {
        assert_eq!(correction(0, PERIOD - 50), 50);
        assert_eq!(correction(PERIOD - 30, 25), -55);
        assert_eq!(correction(4800, PERIOD * 2 + 4800), 0);
    }

    #[test]
    fn bounds_each_step() {
        assert_eq!(correction(4800, 0), 500);
        assert_eq!(correction(2000, 7200), -500);
    }
}
