// 309. Best Time to Buy And Sell Stock With Cooldown — Medium
// https://leetcode.com/problems/best-time-to-buy-and-sell-stock-with-cooldown/
// Implement the class below. Tests and helpers are not part of your submission.
package neetcode.p0309

import practice.*
import kotlin.math.max

class Solution {
    fun maxProfit(prices: IntArray): Int {
        // 2 states (held stock or not) per day
        val memo = Array<IntArray>(prices.size) { IntArray(2) { -1 } }

        fun aux(day: Int, holding: Boolean): Int {
            // We are at the last day, should either hold or sell
            if (day >= prices.size) return 0
            val status = if (holding) 1 else 0
            val state = memo[day][status]
            if (state != -1) return state

            if (holding) {
                // If we are holding, find the maximum of holding for another day, or selling & skipping 2 days

                memo[day][status] = max(aux(day + 1, true), prices[day] + aux(day + 2, false))
            } else {
                // If we are not holding, find the max where we either buy (curr - price) or we skip
                memo[day][status] = max(-prices[day] + aux(day + 1, true), aux(day + 1, false))
            }

            return memo[day][status]

        }

        return aux(0, false)
    }
}

fun main() {
    runTests(
        "case 1: intArrayOf(1, 2, 3, 0, 2)" to {
            expect(3, Solution().maxProfit(intArrayOf(1, 2, 3, 0, 2)))
        },
        "case 2: intArrayOf(4, 3, 2)" to {
            expect(0, Solution().maxProfit(intArrayOf(4, 3, 2)))
        },
        "case 3: intArrayOf(1, 4)" to {
            expect(3, Solution().maxProfit(intArrayOf(1, 4)))
        },
    )
}
