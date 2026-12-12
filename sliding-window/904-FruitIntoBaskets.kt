// 904. Fruit Into Baskets — Medium
// https://leetcode.com/problems/fruit-into-baskets/
// Implement the class below. Tests and helpers are not part of your submission.
package neetcode.p0904

import practice.*
import kotlin.math.max

class Solution {
    fun totalFruit(fruits: IntArray): Int {
        if (fruits.size <= 2) return fruits.size

        var pair: Pair<Int, Int> = Pair(fruits[0], fruits[1])
        var max = 2
        var left = 0
        for (right in 2 until fruits.size) {
            val curr = fruits[right]
            // Another fruit of the same type
            if (includes(curr, pair)) {
                max = max(max, right - left + 1)
                continue
            }

            // Shift left until new unique combination
            if (pair.second != pair.first) {
                val target = fruits[right - 1]
                // Walk backwards to group duplicate numbers
                for (i in (right - 1) downTo left) {
                    if (fruits[i] != target) {
                        left = i + 1
                        break
                    }
                }

                pair = Pair(fruits[left], curr)
            } else {
                pair = Pair(pair.first, curr)
                max = max(max, right - left + 1)
            }
        }

        return max

    }

    private fun includes(target: Int, pair: Pair<Int, Int>): Boolean {
        return target == pair.first || target == pair.second
    }
}

fun main() {
    runTests(
        "two types" to {
            expect(3, Solution().totalFruit(intArrayOf(1, 2, 1)))
        },
        "third type" to {
            expect(3, Solution().totalFruit(intArrayOf(0, 1, 2, 2)))
        },
        "repeated shrinking" to {
            expect(4, Solution().totalFruit(intArrayOf(1, 2, 3, 2, 2)))
        },

        "failed test case" to {
            expect(5, Solution().totalFruit(intArrayOf(3, 3, 3, 1, 2, 1, 1, 2, 3, 3, 4)))
        },
        "value at end" to {
            expect(4, Solution().totalFruit(intArrayOf(0, 0, 1, 1)))
        },
        "new pair dynamic shift" to {
            expect(5, Solution().totalFruit(intArrayOf(0, 1, 6, 6, 4, 4, 6)))
        }
    )
}
