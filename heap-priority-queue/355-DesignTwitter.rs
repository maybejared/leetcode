// 355. Design Twitter — Medium
// https://leetcode.com/problems/design-twitter/

struct Twitter;

#[allow(unused_variables)]
impl Twitter {
    pub fn new() -> Self {
        todo!()
    }
    pub fn post_tweet(&mut self, user_id: i32, tweet_id: i32) {
        todo!()
    }
    pub fn get_news_feed(&self, user_id: i32) -> Vec<i32> {
        todo!()
    }
    pub fn follow(&mut self, follower_id: i32, followee_id: i32) {
        todo!()
    }
    pub fn unfollow(&mut self, follower_id: i32, followee_id: i32) {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn follow_and_unfollow() {
        let mut t = Twitter::new();
        t.post_tweet(1, 10);
        t.follow(1, 2);
        t.post_tweet(2, 20);
        assert_eq!(vec![20, 10], t.get_news_feed(1));
        t.unfollow(1, 2);
        assert_eq!(vec![10], t.get_news_feed(1));
    }

    #[test]
    fn ten_most_recent() {
        let mut t = Twitter::new();
        for i in 1..=12 {
            t.post_tweet(1, i);
        }
        assert_eq!((3..=12).rev().collect::<Vec<_>>(), t.get_news_feed(1));
    }

    #[test]
    fn empty_and_duplicate_follow() {
        let mut t = Twitter::new();
        assert_eq!(Vec::<i32>::new(), t.get_news_feed(9));
        t.follow(1, 2);
        t.follow(1, 2);
        t.post_tweet(2, 5);
        assert_eq!(vec![5], t.get_news_feed(1));
        t.unfollow(1, 3);
    }
}
