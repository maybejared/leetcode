// 300. Longest Increasing Subsequence — Medium
// https://leetcode.com/problems/longest-increasing-subsequence/
// Implement the class below. Tests and helpers are not part of your submission.
package neetcode.p0300

import practice.*
import kotlin.math.max

class Solution {
    // Using Dyanmic Programming
    fun lengthOfLIS(nums: IntArray): Int {
        val memo: IntArray = IntArray(nums.size).also {
            it.fill(1)
        }

        var curr: Int = 1

        for (i in 1 until nums.size) {
            for (j in i - 1 downTo 0) {
                if (nums[i] > nums[j]) {
                    memo[i] = max(memo[j] + 1, memo[i])
                    curr = max(curr, memo[i])
                }
            }
        }

        return curr
    }
}

fun main() {
    runTests(
        "case 1: intArrayOf(4, 1, 3, 2, 5)" to {
            expect(3, Solution().lengthOfLIS(intArrayOf(4, 1, 3, 2, 5)))
        },
        "case 2: intArrayOf(2, 2, 2)" to {
            expect(1, Solution().lengthOfLIS(intArrayOf(2, 2, 2)))
        },
        "case 3: intArrayOf(5, 4, 3)" to {
            expect(1, Solution().lengthOfLIS(intArrayOf(5, 4, 3)))
        },
    )
}
