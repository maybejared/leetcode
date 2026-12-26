// 416. Partition Equal Subset Sum — Medium
// https://leetcode.com/problems/partition-equal-subset-sum/
// Implement the class below. Tests and helpers are not part of your submission.
package neetcode.p0416

import practice.*

class Solution {
    fun canPartition(nums: IntArray): Boolean {
        // Not divisible by 2. No half half exists
        if (nums.sum().mod(2) != 0) return false
        val target = nums.sum() / 2

        // 2D Memoisation with visited
        val memo: Array<Array<Boolean?>> = Array(nums.size) { arrayOfNulls<Boolean>(target + 1) }

        fun aux(target: Int, index: Int): Boolean {
            if (target == 0) return true
            if (target < 0 || nums.size == index) return false

            memo[index][target]?.let { return it }

            val result = aux(target - nums[index], index + 1) ||
                    aux(target, index + 1)

            memo[index][target] = result
            return result
        }

        memo[target] = aux(target, 0).run {
            return this
        }

    }
}

fun main() {
    runTests(
        "case 1: intArrayOf(2, 2, 3, 5)" to {
            expect(false, Solution().canPartition(intArrayOf(2, 2, 3, 5)))
        },
        "case 2: intArrayOf(1, 2, 3, 4)" to {
            expect(true, Solution().canPartition(intArrayOf(1, 2, 3, 4)))
        },
        "case 3: intArrayOf(1, 2)" to {
            expect(false, Solution().canPartition(intArrayOf(1, 2)))
        },
    )
}
