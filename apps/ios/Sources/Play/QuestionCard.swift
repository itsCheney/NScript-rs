// SPDX-License-Identifier: GPL-2.0-or-later

import SwiftUI

/// What the game asks the player to type, over the dimmed game. A following question needs a new
/// identity, so that it starts with its own text.
struct QuestionCard: View {
    let question: Question
    let answer: (String) -> Void
    @State private var text: String
    @State private var isSent = false
    @FocusState private var isFocused: Bool

    /// The length of a question that has no real limit.
    private static let noLimit = 1000

    init(question: Question, answer: @escaping (String) -> Void) {
        self.question = question
        self.answer = answer
        _text = State(initialValue: question.value)
    }

    /// As the engine counts: ASCII and half-width kana are 1, all others 2.
    private var length: Int {
        text.unicodeScalars.reduce(0) { sum, scalar in
            let isNarrow = scalar.value <= 0x7F || (0xFF61...0xFF9F).contains(scalar.value)
            return sum + (isNarrow && !question.isWide ? 1 : 2)
        }
    }

    private var hasLimit: Bool { question.maxLength != Self.noLimit }
    private var isTooLong: Bool { hasLimit && length > question.maxLength }

    var body: some View {
        // Its place ends above the keyboard. It scrolls if even that is too low.
        GeometryReader { space in
            ScrollView {
                card
                    .frame(maxWidth: 420)
                    .padding(8)
                    .frame(maxWidth: .infinity, minHeight: space.size.height)
            }
            .scrollBounceBehavior(.basedOnSize)
        }
        // No touch goes through to the game.
        .background {
            Color.black.opacity(0.6)
                .ignoresSafeArea()
                .onTapGesture {}
        }
        .accessibilityAddTraits(.isModal)
        .onAppear { isFocused = true }
    }

    /// Low enough for a small phone that is sideways: the button is beside the field.
    private var card: some View {
        VStack(alignment: .leading, spacing: 8) {
            Text(verbatim: question.text)
                .font(.headline)
                .foregroundStyle(Theme.ink)
            HStack(spacing: 10) {
                field
                Button("OK") { send() }
                    .buttonStyle(PrimaryButtonStyle())
                    .frame(width: 76)
                    .disabled(isTooLong || isSent)
                    .opacity(isTooLong || isSent ? 0.4 : 1)
            }
            if hasLimit {
                Text(verbatim: "\(length) / \(question.maxLength)")
                    .font(.footnote.monospacedDigit())
                    .foregroundStyle(isTooLong ? Theme.danger : Theme.sub)
            }
        }
        .padding(14)
        .background(Theme.card, in: RoundedRectangle(cornerRadius: 14))
    }

    /// The text is never changed here, as that would break input methods.
    private var field: some View {
        TextField("", text: $text)
            .focused($isFocused)
            .keyboardType(question.isNumber ? .numbersAndPunctuation : .default)
            .autocorrectionDisabled()
            .textInputAutocapitalization(.never)
            .submitLabel(.done)
            .onSubmit { send() }
            .foregroundStyle(Theme.ink)
            .padding(.horizontal, 12)
            .frame(minHeight: 52)
            .background(Theme.background, in: RoundedRectangle(cornerRadius: 10))
            .accessibilityLabel(Text(verbatim: question.text))
    }

    private func send() {
        guard !isSent else { return }
        if isTooLong {
            // The return key has taken the keyboard away.
            DispatchQueue.main.async { isFocused = true }
            return
        }
        isSent = true
        answer(text)
    }
}
