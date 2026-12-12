// 76. Minimum Window Substring — Hard
// https://leetcode.com/problems/minimum-window-substring/
// Implement the class below. Tests and helpers are not part of your submission.
package neetcode.p0076

import practice.*

class Solution {
    fun minWindow(s: String, t: String): String {
        // Declare list of characters we still need to include to build a valid window
        val setT: Set<Char> = t.toHashSet()
        val queue: MutableSet<Char> = t.toHashSet()
        val occS: MutableMap<Char, Int> = mutableMapOf()
        // Count sort O(n )
        val occT: Map<Char, Int> = t.groupingBy { it }.eachCount()

        var best: Pair<Int, Int>? = null
        var left = 0

        for (right in s.indices) {
            // Expansion
            val curr: Char = s[right]
            if (setT.contains(curr)) {
                val occ = occS.getOrDefault(curr, 0) + 1
                occS[curr] = occ
                // Remove character from queue if conditions met
                if (occ == occT[curr]) {
                    queue.remove(curr)
                }
            }

            // valid substring found. Reduce till broken
            while (queue.isEmpty() && left <= right) {
                if (left == right) {
                    if (isShorterWindow(best, left, right)) {
                        best = Pair(left, right)
                        left++
                        break
                    }
                }

                val currL: Char = s[left]
                // We are removing an element of T - Check for current validity
                if (setT.contains(currL)) {
                    val currOccS = occS.computeIfPresent(currL) { _, count -> (count - 1).takeIf { it > 0 } } ?: 0
                    // If we no longer meet requirments for character => add back to queue
                    if (currOccS < (occT[currL] ?: 1)) {
                        queue.add(currL)
                        if (isShorterWindow(best, left, right)) {
                            best = Pair(left, right)
                        }

                    }
                }

                left++
            }
        }

        return if (best == null) "" else s.subSequence(best.first, best.second + 1).toString()
    }

    private fun isShorterWindow(curr: Pair<Int, Int>?, left: Int, right: Int): Boolean {
        if (curr == null) return true
        return (curr.second - curr.first) > (right - left)
    }
}

fun main() {
    runTests(
        "case 1: \"cabefgecdaecf\", \"cae\"" to {
            expect("aec", Solution().minWindow("cabefgecdaecf", "cae"))
        },
        "case 2: \"a\", \"aa\"" to {
            expect("", Solution().minWindow("a", "aa"))
        },
        "case 2: \"a\", \"a\"" to {
            expect("a", Solution().minWindow("a", "a"))
        },
        "case 3: \"aaab\", \"aab\"" to {
            expect("aab", Solution().minWindow("aaab", "aab"))
        },
    )
}
