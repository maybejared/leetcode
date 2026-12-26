// 221. Maximal Square — Medium
// https://leetcode.com/problems/maximal-square/
// Implement the class below. Tests and helpers are not part of your submission.
package neetcode.p0221

import practice.*
import kotlin.math.max
import kotlin.math.min
import kotlin.math.pow

class Solution {
    fun maximalSquare(matrix: Array<CharArray>): Int {
        val row = matrix.size
        val col = matrix.first().size
        val memo = Array<IntArray>(row) { IntArray(col) { -1 } }
        var max = 0

        fun aux(r: Int, c: Int): Int {
            if (r == row || c == col) return 0

            val state = memo[r][c]
            if (state != -1) return state

            // We have found a square that is invalid and we cannot expand
            if (matrix[r][c] == '0') return 0

            // Try and expand, if all neighbours are valid, we can expand the width (1+1)
            memo[r][c] = 1 + sequenceOf(aux(r + 1, c), aux(r, c + 1), aux(r + 1, c + 1)).min()
            max = max(memo[r][c], max)
            return memo[r][c]


        }

        for (r in 0 until row) {
            for (c in 0 until col) {
                if (matrix[r][c] == '1') aux(r, c)
            }
        }

        return max * max
    }
}

fun main() {
    runTests(
        "area of largest square" to {
            expect(4, Solution().maximalSquare(chars("10100", "10111", "11111", "10010")))
        },
        "no filled cells" to {
            expect(0, Solution().maximalSquare(chars("00", "00")))
        },
        "single row" to {
            expect(1, Solution().maximalSquare(chars("1111")))
        },
        "whole square" to {
            expect(9, Solution().maximalSquare(chars("111", "111", "111")))
        },
    )
}
