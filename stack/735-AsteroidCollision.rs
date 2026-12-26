// 735. Asteroid Collision — Medium
// https://leetcode.com/problems/asteroid-collision/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn asteroid_collision(asteroids: Vec<i32>) -> Vec<i32> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn larger_survives() {
        assert_eq!(vec![5, 10], Solution::asteroid_collision(vec![5, 10, -5]));
    }

    #[test]
    fn equal_collision() {
        assert_eq!(Vec::<i32>::new(), Solution::asteroid_collision(vec![8, -8]));
    }

    #[test]
    fn chain_collision() {
        assert_eq!(vec![10], Solution::asteroid_collision(vec![10, 2, -5]));
    }

    #[test]
    fn moving_apart() {
        assert_eq!(
            vec![-2, -1, 1, 2],
            Solution::asteroid_collision(vec![-2, -1, 1, 2])
        );
    }
}
