// 5. Longest Palindromic Substring — Medium
// https://leetcode.com/problems/longest-palindromic-substring/
// Implement the class below. Tests and helpers are not part of your submission.
package neetcode.p0005

import practice.*

class Solution {
    fun longestPalindrome(s: String): String {
        val memo: Array<BooleanArray> = Array<BooleanArray>(s.length) { BooleanArray(s.length) { false } }
        var max: Int = 1
        var ml: Int = 0
        var mr: Int = 0

        fun aux(left: Int, right: Int, single: Char? = null) {
            if (left < 0 || right > s.length) return

            val state = memo[left][right]
            // Current range has been covered already 
            if (state) return

            // Mark a state as visited
            memo[left][right] = true

            // We still exist in an environment where we can expand through single dimensions
            if (single != null) {
                // Check left and right to see if they match the same letter as what we already have
                if (left > 0 && s[left - 1] == single) {
                    if (right - (left - 1) + 1 > max) {
                        ml = left - 1
                        mr = right
                        max = mr - ml + 1
                    }

                    // Traverse
                    aux(left - 1, right, single)
                }
                if (right < s.length - 1 && s[right + 1] == single) {
                    if ((right + 1) - left + 1 > max) {
                        ml = left
                        mr = right + 1
                        max = mr - ml + 1
                    }
                    aux(left, right + 1, single)
                }
            }

            // Perform a double expansion
            if (left > 0 && right < s.length - 1) {
                val l = s[left - 1]
                val r = s[right + 1]
                // Matching expansion so creates new palindrome
                if (l == r) {
                    if ((right + 1) - (left - 1) + 1 > max) {
                        ml = left - 1
                        mr = right + 1
                        max = mr - ml + 1
                    }
                    aux(left - 1, right + 1, if (l == single) single else null)
                }
            }


        }

        for (i in s.indices) {
            aux(i, i, s[i])
        }

        return s.subSequence(ml, mr + 1).toString()
    }
}

fun main() {
    runTests(
        "either tied answer" to {
            val result = Solution().longestPalindrome("babad"); check(
            result in setOf(
                "bab",
                "aba"
            )
        ) { "Expected bab or aba, got $result" }
        },
        "even length" to {
            expect("abba", Solution().longestPalindrome("xabbay"))
        },
        "singleton" to {
            expect("q", Solution().longestPalindrome("q"))
        },
    )
}
