// 91. Decode Ways — Medium
// https://leetcode.com/problems/decode-ways/
// Implement the class below. Tests and helpers are not part of your submission.
package neetcode.p0091

import practice.*

class Solution {
    fun numDecodings(s: String): Int {
        // Convert to singular num array
        val nums = s.map { it.digitToInt() }

        // Leading zeroes don't decode
        if (nums.first() == 0) return 0
        if (nums.size == 1) return 1

        var sum = 0
        var prev2: Int = 1
        var prev1: Int = 1

        for (i in 1 until nums.size) {
            val prev = nums[i - 1]
            val curr = nums[i]

            // Has 0, must always be a pair
            if (curr == 0) {
                // Check if we can decode this string
                if (prev == 1 || prev == 2) {
                    sum = prev2
                    prev1 = sum
                    continue
                }

                return 0
            }

            if (hasPair(prev, curr)) {
                sum = prev1 + prev2
                prev2 = prev1
                prev1 = sum
                continue
            }

            // Cannot build pair. Must always be unique single digit entries (ie. No unique combinations)
            sum = prev1
            prev2 = prev1
            prev1 = sum
        }

        return sum
    }

    private fun hasPair(first: Int, second: Int): Boolean {
        // Only accept 10-26
        if (first == 0 || first > 2) return false
        // 10 -> 19 acceptable
        if (first == 1) return true

        // Accept 20 -> 26
        return second <= 6
    }
}

fun main() {
    runTests(
        "case 1: \"121\"" to {
            expect(3, Solution().numDecodings("121"))
        },
        "case 2: \"06\"" to {
            expect(0, Solution().numDecodings("06"))
        },
        "case 3: \"2101\"" to {
            expect(1, Solution().numDecodings("2101"))
        },
        "case 4: \"0\"" to {
            expect(0, Solution().numDecodings("0"))
        },
        "case 5: \"10\"" to {
            expect(1, Solution().numDecodings("10"))
        },
        "case 6: \"1123\"" to {
            expect(5, Solution().numDecodings("1123"))
        },
    )
}
