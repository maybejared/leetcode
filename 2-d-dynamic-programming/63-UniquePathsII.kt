// 63. Unique Paths II — Medium
// https://leetcode.com/problems/unique-paths-ii/
// Implement the class below. Tests and helpers are not part of your submission.
package neetcode.p0063

import practice.*

class Solution {
    fun uniquePathsWithObstacles(obstacleGrid: Array<IntArray>): Int {
        val m = obstacleGrid.size
        val n = obstacleGrid.first().size

        val memo: Array<IntArray> =
            Array<IntArray>(m) { IntArray(n) { 0 } }.also {
                it[0][0] = 1
            }

        if (obstacleGrid[0][0] == 1 || obstacleGrid[m - 1][n - 1] == 1) return 0

        for (i in 0 until m) {
            for (j in 0 until n) {
                if (obstacleGrid[i][j] == 1) {
                    memo[i][j] = -1
                    continue
                }

                // There is a previous spot on top & it was not marked as an invalid spot in a previous encounter
                if (j > 0 && memo[i][j - 1] != -1) memo[i][j] += memo[i][j - 1]
                // There is a previous spot to the left
                if (i > 0 && memo[i - 1][j] != -1) memo[i][j] += memo[i - 1][j]
            }
        }

        return memo[m - 1][n - 1]
    }
}

fun main() {
    runTests(
        "central obstacle" to {
            expect(
                2,
                Solution().uniquePathsWithObstacles(
                    arrayOf(
                        intArrayOf(0, 0, 0),
                        intArrayOf(0, 1, 0),
                        intArrayOf(0, 0, 0)
                    )
                )
            )
        },
        "blocked start" to {
            expect(0, Solution().uniquePathsWithObstacles(arrayOf(intArrayOf(1))))
        },
        "single open cell" to {
            expect(1, Solution().uniquePathsWithObstacles(arrayOf(intArrayOf(0))))
        },
        "blocked destination" to {
            expect(0, Solution().uniquePathsWithObstacles(arrayOf(intArrayOf(0, 0), intArrayOf(0, 1))))
        },
    )
}
