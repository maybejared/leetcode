// 3. Longest Substring Without Repeating Characters — Medium
// https://leetcode.com/problems/longest-substring-without-repeating-characters/
// Implement the class below. Tests and helpers are not part of your submission.
package neetcode.p0003

import practice.*
import kotlin.math.max

class Solution {
    fun lengthOfLongestSubstring(s: String): Int {
        var max = 0
        val occ: MutableSet<Char> = mutableSetOf()
        var left = 0
        var right = 0

        while (right < s.length) {
            val letter = s[right]

            // Exists in window already - Shift left & pop
            if (occ.contains(letter)) {
                // Continue to pop until no more duplicates
                while (occ.contains(letter)) {
                    val removed = s[left]
                    occ.remove(removed)
                    left++
                }
                occ.add(letter)
                right++


            } else {
                max = max(right - left + 1, max)
                right++
                occ.add(letter)
            }
        }
        return max

    }
}

fun main() {
    runTests(
        "case 1: \"abcaef\"" to {
            expect(5, Solution().lengthOfLongestSubstring("abcaef"))
        },
        "case 2: \"zzzz\"" to {
            expect(1, Solution().lengthOfLongestSubstring("zzzz"))
        },
        "case 3: \"\"" to {
            expect(0, Solution().lengthOfLongestSubstring(""))
        },
        "case 4: \"abba\"" to {
            expect(2, Solution().lengthOfLongestSubstring("abba"))
        },
    )
}
