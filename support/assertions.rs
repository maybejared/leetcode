#![allow(dead_code)]
use std::collections::BTreeSet;
use std::fmt::Debug;

pub fn assert_near(expected: f64, actual: f64) {
    assert!(
        (actual - expected).abs() <= 1e-9 * expected.abs().max(1.0),
        "expected {expected}, got {actual}"
    );
}

pub fn assert_unordered<T: Ord + Debug>(mut expected: Vec<T>, mut actual: Vec<T>) {
    expected.sort();
    actual.sort();
    assert_eq!(expected, actual);
}

pub fn assert_groups<T: Ord + Debug>(mut expected: Vec<Vec<T>>, mut actual: Vec<Vec<T>>) {
    for group in expected.iter_mut().chain(&mut actual) {
        group.sort();
    }
    assert_unordered(expected, actual);
}

pub fn chars(rows: &[&str]) -> Vec<Vec<char>> {
    rows.iter().map(|row| row.chars().collect()).collect()
}

pub fn assert_course_order(n: i32, edges: &[Vec<i32>], order: Vec<i32>) {
    assert_unordered((0..n).collect(), order.clone());
    let mut positions = vec![0; n as usize];
    for (index, course) in order.into_iter().enumerate() {
        positions[course as usize] = index;
    }
    for edge in edges {
        assert!(positions[edge[1] as usize] < positions[edge[0] as usize]);
    }
}

pub fn assert_alien_order(words: &[String], order: String) {
    let letters: BTreeSet<_> = words.iter().flat_map(|word| word.chars()).collect();
    assert_eq!(letters.len(), order.chars().count());
    assert_eq!(letters, order.chars().collect());
    for pair in words.windows(2) {
        if let Some((a, b)) = pair[0].chars().zip(pair[1].chars()).find(|(a, b)| a != b) {
            assert!(order.find(a).unwrap() < order.find(b).unwrap());
        } else {
            assert!(pair[0].len() <= pair[1].len());
        }
    }
}
