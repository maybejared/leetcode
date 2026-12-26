// 322. Coin Change — Medium
// https://leetcode.com/problems/coin-change/
// Implement the class below. Tests and helpers are not part of your submission.
package neetcode.p0322

import practice.*
import kotlin.math.min

class Solution {
    fun coinChange(coins: IntArray, amount: Int): Int {
        if (amount == 0) return 0
        val memo = IntArray(amount + 1).also {
            it.fill(0)
        }
        for (i in 1 until amount + 1) {
            // Build potential indexes that can create amount
            var min: Int = Int.MAX_VALUE

            // Find minimum amount of coins
            coins.forEach {
                // Check if sum can be made
                if (i - it < 0 || memo[i - it] == -1) return@forEach
                min = min(min, memo[i - it] + 1)
            }

            if (min == Int.MAX_VALUE) memo[i] = -1 else memo[i] = min
        }

        return memo.last()
    }
}

fun main() {
    runTests(
        "case 1: intArrayOf(1, 3, 4), 6" to {
            expect(2, Solution().coinChange(intArrayOf(1, 3, 4), 6))
        },
        "case 2: intArrayOf(4, 6), 5" to {
            expect(-1, Solution().coinChange(intArrayOf(4, 6), 5))
        },
        "case 3: intArrayOf(2), 0" to {
            expect(0, Solution().coinChange(intArrayOf(2), 0))
        },
    )
}
