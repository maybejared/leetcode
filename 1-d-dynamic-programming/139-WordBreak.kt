// 139. Word Break — Medium
// https://leetcode.com/problems/word-break/
// Implement the class below. Tests and helpers are not part of your submission.
package neetcode.p0139

import practice.*

class Solution {
    fun wordBreak(s: String, wordDict: List<String>): Boolean {

        // Nullable boolean array
        val memo: Array<Boolean?> = arrayOfNulls(s.length)

        fun aux(curr: Int): Boolean {
            if (curr > s.length) return false
            if (curr == s.length) return true

            // Check if we can complete from this subrange
            val state: Boolean? = memo[curr]
            if (state != null) return state


            // Find next word
            wordDict.forEach {
                if (curr + it.length > s.length) return@forEach
                // Try and match word with current index
                for (i in it.indices) {
                    if (s[curr + i] != it[i]) return@forEach
                }

                // Found a match, try and traverse deeper
                memo[curr] = true && aux(curr + it.length)
                if (memo[curr] == true) return memo[curr]!!
            }

            // We have exhausted all options
            memo[curr] = false
            return false
        }

        return aux(0)
    }
}

fun main() {
    runTests(
        "case 1: \"applepieapple\", listOf(\"apple\", \"pie\")" to {
            expect(true, Solution().wordBreak("applepieapple", listOf("apple", "pie")))
        },
        "case 2: \"catsandog\", listOf(\"cats\", \"dog\", \"sand\", \"and\", \"cat\")" to {
            expect(false, Solution().wordBreak("catsandog", listOf("cats", "dog", "sand", "and", "cat")))
        },
        "case 3: \"aaaa\", listOf(\"aa\")" to {
            expect(true, Solution().wordBreak("aaaa", listOf("aa")))
        },
        "case 4: \"a\", listOf(\"b\")" to {
            expect(false, Solution().wordBreak("a", listOf("b")))
        },
        "case 5: \"cars\", listOf(\"car\", \"ca\", \"rs\")" to {
            expect(false, Solution().wordBreak("cars ", listOf("car", "ca", "rs")))
        },

    )
}
