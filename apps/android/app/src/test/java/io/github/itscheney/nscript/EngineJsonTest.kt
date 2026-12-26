// SPDX-License-Identifier: GPL-2.0-or-later
package io.github.itscheney.nscript

import io.github.itscheney.nscript.add.safeName
import io.github.itscheney.nscript.engine.EngineException
import io.github.itscheney.nscript.engine.Game
import io.github.itscheney.nscript.engine.PlayState
import io.github.itscheney.nscript.engine.Question
import io.github.itscheney.nscript.engine.Slot
import io.github.itscheney.nscript.engine.Stage
import io.github.itscheney.nscript.engine.answerOf
import io.github.itscheney.nscript.engine.fontName
import io.github.itscheney.nscript.engine.request
import org.json.JSONArray
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertThrows
import org.junit.Test

class EngineJsonTest {
    @Test
    fun gamesWithAndWithoutInfo() {
        val games = Game.list(
            JSONArray(
                """[{"id":"a","title":"A","encoding":"GBK","width":640,"height":480,"archives":1,
                "hasFont":false,"bytes":5,"error":null,"saves":2,"continuedAt":7,"cover":null,"lastPicture":"/p"},
                {"id":"b","error":"broken","saves":0,"continuedAt":null,"cover":null,"lastPicture":null}]""",
            ),
        )
        assertEquals("A", games[0].title)
        assertEquals(7L, games[0].continuedAt)
        assertNull(games[0].error)
        assertNull(games[0].cover)
        assertNull(games[1].info)
        assertEquals("b", games[1].title)
        assertEquals("broken", games[1].error)
    }

    @Test
    fun stateOfAGame() {
        val state = PlayState.of(
            JSONObject(
                """{"revision":3,"stage":"playing","title":"","width":640,"height":480,"page":"x",
                "finishedPages":0,"waitsFor":"click","isAutomatic":true,"isSkipping":false,
                "menuIsOpen":false,"question":null,"message":null}""",
            ),
        )
        assertEquals(Stage.Playing, state.stage)
        assertNull(state.question)
        assertNull(state.message)
    }

    @Test
    fun questionOfAGame() {
        val question = Question.of(
            JSONObject(
                """{"number":2,"text":"Name?","value":"A","maxLength":12,"isWide":true,"isNumber":false}""",
            ),
        )
        assertEquals(Question(2, "Name?", "A", 12, isWide = true, isNumber = false), question)
    }

    @Test
    fun savesWithAndWithoutPictures() {
        val slots = Slot.list(
            JSONArray("""[{"number":1,"savedAt":7,"picture":"/p.png"},{"number":2,"savedAt":null,"picture":null}]"""),
        )
        assertEquals(Slot(1, 7, "/p.png"), slots[0])
        assertEquals(Slot(2, null, null), slots[1])
    }

    @Test
    fun theOwnFont() {
        assertEquals("Mine", fontName(answerOf("""{"ok":{"name":"Mine"}}""")))
        assertNull(fontName(answerOf("""{"ok":null}""")))
    }

    @Test
    fun answersAndRequests() {
        assertEquals(1, answerOf("""{"ok":1}"""))
        assertThrows(EngineException::class.java) { answerOf("""{"error":"no"}""") }
        assertEquals("""{"call":"x"}""", request("x", "a" to null).toString())
    }

    @Test
    fun namesFromOtherAppsStayInTheirFolder() {
        assertNull(safeName(".."))
        assertNull(safeName("a/b"))
        assertEquals("0.txt", safeName("0.txt"))
    }
}
