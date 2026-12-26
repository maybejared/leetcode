// 62. Unique Paths — Medium
// https://leetcode.com/problems/unique-paths/
// Implement the class below. Tests and helpers are not part of your submission.
package neetcode.p0062

import practice.*

class Solution {
    fun uniquePaths(m: Int, n: Int): Int {
        val memo: Array<IntArray> = Array<IntArray>(m) { IntArray(n) { 0 } }.also {
            it[0][0] = 1
        }

        for (i in 0 until m) {
            for (j in 0 until n) {
                // There is a previous spot on top
                if (j > 0) memo[i][j] += memo[i][j - 1]
                // There is a previous spot to the left
                if (i > 0) memo[i][j] += memo[i - 1][j]
            }
        }

        return memo[m - 1][n - 1]
    }
}

fun main() {
    runTests(
        "case 1: 3, 4" to {
            expect(10, Solution().uniquePaths(3, 4))
        },
        "case 2: 1, 5" to {
            expect(1, Solution().uniquePaths(1, 5))
        },
        "case 3: 2, 2" to {
            expect(2, Solution().uniquePaths(2, 2))
        },
    )
}
