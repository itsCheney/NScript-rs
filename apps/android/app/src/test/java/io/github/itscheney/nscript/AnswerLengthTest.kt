// SPDX-License-Identifier: GPL-2.0-or-later
package io.github.itscheney.nscript

import io.github.itscheney.nscript.play.answerLength
import org.junit.Assert.assertEquals
import org.junit.Test

class AnswerLengthTest {
    @Test
    fun narrowCharactersCountOnceAndOthersTwice() {
        assertEquals(0, answerLength("", isWide = false))
        assertEquals(3, answerLength("a1\u007f", isWide = false))
        assertEquals(2, answerLength("\u0080", isWide = false))
        // Half-width katakana, from the first to the last.
        assertEquals(2, answerLength("\uff61\uff9f", isWide = false))
        assertEquals(4, answerLength("\uff60\uffa0", isWide = false))
        assertEquals(5, answerLength("花子a", isWide = false))
        // One character of two UTF-16 units.
        assertEquals(2, answerLength("\uD842\uDFB7", isWide = false))
    }

    @Test
    fun everythingCountsTwiceWhenWide() {
        assertEquals(6, answerLength("a\uff71花", isWide = true))
    }
}
