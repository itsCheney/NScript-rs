// SPDX-License-Identifier: GPL-2.0-or-later
package io.github.itscheney.nscript.play

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import io.github.itscheney.nscript.R
import io.github.itscheney.nscript.engine.Question
import kotlinx.coroutines.flow.first

/** The limit of a question that has none of its own. */
private const val NO_LIMIT = 1000

/** How long a text is as the engine counts it: narrow characters as 1 and all others as 2. */
fun answerLength(text: String, isWide: Boolean): Int {
    var length = 0
    var at = 0
    while (at < text.length) {
        val c = text.codePointAt(at)
        length += if (!isWide && (c <= 0x7F || c in 0xFF61..0xFF9F)) 1 else 2
        at += Character.charCount(c)
    }
    return length
}

/**
 * Asks the player to type. It stays until it is answered.
 *
 * It fills the window so that it stays above the keyboard, also held sideways, where there is
 * little room; so the button is beside the field.
 */
@Composable
fun QuestionDialog(question: Question, onAnswer: (String) -> Unit) {
    var field by rememberSaveable(stateSaver = TextFieldValue.Saver) {
        mutableStateOf(TextFieldValue(question.value, TextRange(question.value.length)))
    }
    var isSent by remember { mutableStateOf(false) }
    // The text is never cut, which would break input methods; it only cannot be sent.
    val length = answerLength(field.text, question.isWide)
    val hasLimit = question.maxLength < NO_LIMIT
    val isTooLong = hasLimit && length > question.maxLength

    fun send() {
        if (isSent || isTooLong) return
        isSent = true
        onAnswer(field.text)
    }

    Dialog(
        onDismissRequest = {},
        properties = DialogProperties(
            dismissOnBackPress = false,
            dismissOnClickOutside = false,
            usePlatformDefaultWidth = false,
            decorFitsSystemWindows = false,
        ),
    ) {
        // Back would open the menu of the game, which throws the question away.
        BackHandler {}
        val focus = remember { FocusRequester() }
        val window = LocalWindowInfo.current
        LaunchedEffect(Unit) {
            // The keyboard only opens for a window that has the focus.
            snapshotFlow { window.isWindowFocused }.first { it }
            focus.requestFocus()
        }
        Box(Modifier.fillMaxSize().safeDrawingPadding().padding(16.dp), Alignment.Center) {
            Surface(
                Modifier.widthIn(max = 560.dp).fillMaxWidth(),
                shape = RoundedCornerShape(16.dp),
                color = MaterialTheme.colorScheme.surfaceContainerHigh,
            ) {
                Column(
                    Modifier.verticalScroll(rememberScrollState()).padding(16.dp, 12.dp),
                    verticalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    Text(question.text, style = MaterialTheme.typography.titleMedium)
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        OutlinedTextField(
                            value = field,
                            onValueChange = { field = it },
                            modifier = Modifier.weight(1f).focusRequester(focus),
                            singleLine = true,
                            isError = isTooLong,
                            supportingText = if (hasLimit) {
                                { Text("$length / ${question.maxLength}") }
                            } else {
                                null
                            },
                            keyboardOptions = KeyboardOptions(
                                // The keyboard for numbers often has no minus, the one for phones does.
                                keyboardType = if (question.isNumber) KeyboardType.Phone else KeyboardType.Text,
                                imeAction = ImeAction.Done,
                            ),
                            keyboardActions = KeyboardActions(onDone = { send() }),
                        )
                        TextButton(onClick = ::send, Modifier.padding(top = 4.dp), enabled = !isTooLong && !isSent) {
                            Text(stringResource(R.string.ok))
                        }
                    }
                }
            }
        }
    }
}
