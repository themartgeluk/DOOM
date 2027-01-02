//! Original DOOM 16.16 fixed-point arithmetic.

pub type Fixed = i32;
pub const FRACBITS: u32 = 16;
pub const FRACUNIT: Fixed = 1 << FRACBITS;

/// Multiply two 16.16 values, preserving the original arithmetic shift.
#[inline]
pub const fn fixed_mul(a: Fixed, b: Fixed) -> Fixed {
    (((a as i64) * (b as i64)) >> FRACBITS) as Fixed
}

/// Divide using the classic DOOM overflow guard and 16.16 scaling.
///
/// The overflow guard is intentionally retained for gameplay compatibility.
#[inline]
pub fn fixed_div(a: Fixed, b: Fixed) -> Fixed {
    let aa = (a as i64).abs();
    let bb = (b as i64).abs();

    if b == 0 || (aa >> 14) >= bb {
        return if (a ^ b) < 0 { i32::MIN } else { i32::MAX };
    }

    (((a as i64) * (FRACUNIT as i64)) / (b as i64)) as Fixed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn integer_multiplication_matches_16_16() {
        assert_eq!(fixed_mul(FRACUNIT, FRACUNIT), FRACUNIT);
        assert_eq!(fixed_mul(FRACUNIT / 2, FRACUNIT / 2), FRACUNIT / 4);
        assert_eq!(fixed_mul(-FRACUNIT, FRACUNIT / 2), -FRACUNIT / 2);
    }

    #[test]
    fn division_matches_16_16() {
        assert_eq!(fixed_div(FRACUNIT, FRACUNIT / 2), FRACUNIT * 2);
        assert_eq!(fixed_div(-FRACUNIT, FRACUNIT / 2), -FRACUNIT * 2);
    }

    #[test]
    fn division_guard_saturates_like_classic_doom() {
        assert_eq!(fixed_div(1, 0), i32::MAX);
        assert_eq!(fixed_div(-1, 0), i32::MIN);
    }

    #[test]
    fn division_truncates_toward_zero() {
        assert_eq!(fixed_div(1, 3), 21845);
        assert_eq!(fixed_div(-1, 3), -21845);
    }
}
