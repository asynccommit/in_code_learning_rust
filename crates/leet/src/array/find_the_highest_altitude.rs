/// LeetCode 1732. Find the Highest Altitude.
pub struct Solution;

impl Solution {
    /// Scans the gains in O(n) time using O(1) auxiliary space.
    pub fn largest_altitude(gain: Vec<i32>) -> i32 {
        let mut altitude = 0;
        let mut highest = 0;
        for change in gain {
            altitude += change;
            highest = highest.max(altitude);
        }
        highest
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn examples() {
        assert_eq!(Solution::largest_altitude(vec![-5, 1, 5, 0, -7]), 1);
        assert_eq!(Solution::largest_altitude(vec![-4, -3, -2, -1, 4, 3, 2]), 0);
    }

    #[test]
    fn all_downhill_keeps_start_as_highest() {
        assert_eq!(Solution::largest_altitude(vec![-1, -2, -3]), 0);
    }

    #[test]
    fn highest_altitude_can_occur_before_the_end() {
        assert_eq!(Solution::largest_altitude(vec![3, 4, -6, 1]), 7);
    }

    #[test]
    fn zero_gain_can_repeat_the_highest_altitude() {
        assert_eq!(Solution::largest_altitude(vec![2, 0, -2, 2]), 2);
        assert_eq!(Solution::largest_altitude(vec![0]), 0);
    }

    #[test]
    fn positive_single_gain_ends_above_the_start() {
        assert_eq!(Solution::largest_altitude(vec![5]), 5);
    }

    #[test]
    fn maximum_length_and_gain_magnitude() {
        assert_eq!(Solution::largest_altitude(vec![100; 100]), 10_000);
        assert_eq!(Solution::largest_altitude(vec![-100; 100]), 0);
    }
}
