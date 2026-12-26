// 673. Number of Longest Increasing Subsequence — Medium
// https://leetcode.com/problems/number-of-longest-increasing-subsequence/
// Implement the class below. Tests and helpers are not part of your submission.
package neetcode.p0673

import practice.*
import kotlin.math.max

class Solution {


    fun findNumberOfLIS(nums: IntArray): Int {
        val memo = IntArray(nums.size).also {
            it.fill(1)
        }

        // First - Max Length Second - Max Occ
        val counts = IntArray(nums.size) { 1 }
        var max = 1

        for (i in 1 until nums.size) {
            for (j in i - 1 downTo 0) {
                if (nums[i] > nums[j]) {
                    val prev = memo[j]
                    if (prev + 1 < memo[i]) continue

                    // New max found, reset counter
                    if (prev + 1 > memo[i]) {
                        memo[i] = prev + 1
                        counts[i] = counts[j]
                        max = max(max, memo[i])

                        continue
                    }

                    counts[i] += counts[j]
                }
            }
        }

        return counts.filterIndexed { index, num -> memo[index] == max }.sum()
    }
}

fun main() {
    runTests(
        "two longest subsequences" to {
            expect(2, Solution().findNumberOfLIS(intArrayOf(1, 3, 5, 4, 7)))
        },
        "equal elements are separate subsequences" to {
            expect(5, Solution().findNumberOfLIS(intArrayOf(2, 2, 2, 2, 2)))
        },
        "single increasing sequence" to {
            expect(1, Solution().findNumberOfLIS(intArrayOf(1, 2, 3)))
        },
    )
}
