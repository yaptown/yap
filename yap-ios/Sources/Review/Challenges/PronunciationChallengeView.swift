import SwiftUI

struct PronunciationChallengeView: View {
    @Environment(BackgroundController.self) private var background
    @Environment(\.reviewScreen!) private var screen
    @Environment(AudioPlayer.self) private var audio
    @Environment(\.reviewHost!) private var host
    @Environment(\.reviewActions!) private var actions
    let indicator: CardIndicator_Gram_String_String
    let pattern: String
    let guide: PronunciationGuide
    let cues: [PronunciationCue]
    let isNew: Bool
    let timesSeen: UInt32
    private var view: PronunciationView {
        pronunciation_view(pattern: pattern, guide: guide, cues: cues, is_new: isNew, times_type_seen: timesSeen, target_language: screen.target_language)
    }
    var body: some View {
        ReviewStepScrollView {
            if let prompt = view.tutorial_prompt { TutorialHint(prompt: prompt).fadeIn() }
            PronunciationCard(view: view).equatable()
        } actions: {
            if let prompt = view.tutorial_grade_prompt {
                TutorialHint(text: prompt, pointing: .down, arrowSize: 96).fadeIn(duration: 0.3, delay: 1.5)
            }
            Button(view.cant_speak_label) { actions.cantSpeak() }.font(.footnote).foregroundStyle(Color.yapMuted).frame(minHeight: 44)
            GradeButtons(againLabel: view.again_label, rememberedLabel: view.remembered_label, rate: rate)
                .disabled(actions.submitting)
        }
        #if DEBUG
        .onChange(of: DebugHarness.shared.commandID) { _, _ in
            guard DebugHarness.shared.activeScreen == .review else { return }
            let command = DebugHarness.shared.command
            if command == "pron-grade" || command == "grade" { rate(.Remembered) }
            if command == "audio", let cue = cues.first {
                Task { try? await audio.play(request: cue.audio, accessToken: host.accessToken) }
            }
        }
        #endif
    }
    private func rate(_ rating: Rating) {
        guard !actions.submitting else { return }
        background.bump(30)
        audio.stop(); actions.rate([CardReview(card: indicator, rating: rating)])
        if rating != .Again { audio.playEffect("success-2") }
    }
}

private struct PronunciationRow: View {
    @Environment(AudioPlayer.self) private var audio
    @Environment(\.reviewScreen!) private var screen
    let cue: PronunciationCue
    let highlightedSegments: [[HighlightedRun]]
    let chunks: [SentenceChunk]
    let segmentWhitespace: [String]
    let context: String?
    @State private var connectorHeard = false
    private var playing: Bool { audio.currentRequest == cue.audio && audio.isPlaying }
    private var firstConnector: Int? { cue.segments.firstIndex { $0.role == .Connector } }
    private func trailingSpace(_ index: Int) -> String {
        segmentWhitespace[index]
    }
    private func spokenWord(_ index: Int) -> AttributedString {
        let segment = cue.segments[index]
        let current = playing ? cue.segments.lastIndex { $0.start_ms.map { Double($0) <= audio.currentTime * 1000 } ?? false } : nil
        var word = highlightedSegments[index].reduce(into: AttributedString()) { result, run in
            var text = AttributedString(run.text)
            if run.highlighted { text.backgroundColor = .yapCaution.opacity(0.3) }
            result += text
        }
        word.foregroundColor = current == index ? .yapAccent : segment.role == .Connector ? .yapMuted : .yapText
        word.font = .body.weight(segment.role == .Example ? .semibold : .regular)
        if playing, let start = segment.start_ms, audio.currentTime * 1000 < Double(start) { word.foregroundColor = .yapMuted.opacity(0.5) }
        word += AttributedString(trailingSpace(index))
        return word
    }
    private var connector: some View {
        let indices = cue.segments.indices.filter { cue.segments[$0].role == .Connector }
        let target = indices.reduce(into: AttributedString()) { $0 += spokenWord($1) }
        let native = cue.native_connector + (indices.last.map { trailingSpace($0) } ?? "")
        return ZStack {
            Text(native).foregroundStyle(Color.yapMuted).opacity(connectorHeard ? 0 : 1).accessibilityHidden(connectorHeard)
            Text(target).opacity(connectorHeard ? 1 : 0).accessibilityHidden(!connectorHeard)
        }.animation(.easeInOut(duration: 0.3), value: connectorHeard)
    }
    var body: some View {
        // Web's row: a tinted block with the words on the left and the speaker on the right.
        HStack(spacing: 12) {
            VStack(alignment: .leading, spacing: 4) {
                SentenceFlow(spacing: 0) {
                    ForEach(Array(chunks.enumerated()), id: \.offset) { _, chunk in
                        HStack(spacing: 0) {
                            ForEach(chunk.indices, id: \.self) { token in
                                let index = Int(token)
                                if cue.segments[index].role == .Connector {
                                    if index == firstConnector { connector }
                                } else { Text(spokenWord(index)) }
                            }
                        }
                    }
                }.font(.body)
                if let context { Text(context).font(.caption).foregroundStyle(Color.yapMuted) }
            }.frame(maxWidth: .infinity, alignment: .leading)
            AudioButton(request: cue.audio, reviewCount: screen.total_reviews)
        }.padding(12).background(Color.yapMutedSurface.opacity(0.3), in: RoundedRectangle(cornerRadius: 6))
        .onChange(of: playing) { _, playing in if playing { connectorHeard = true } }
    }
}

struct PronunciationPattern: View {
    let view: PronunciationView
    var body: some View { Text(view.positioned_pattern).font(.title2.bold()) }
}

private struct PronunciationCard: View, Equatable {
    let view: PronunciationView

    var body: some View {
        StudyCard(animated: true, raised: true) {
            HStack(alignment: .center, spacing: 8) {
                Color.clear.frame(width: 44, height: 44)
                PronunciationPattern(view: view).multilineTextAlignment(.center).frame(maxWidth: .infinity)
                Color.clear.frame(width: 44, height: 44)
            }
            if let note = view.position_note {
                Text(note).font(.caption).foregroundStyle(Color.yapMuted).frame(maxWidth: .infinity)
            }
            ForEach(Array(view.examples.enumerated()), id: \.offset) { _, example in
                PronunciationRow(cue: example.cue, highlightedSegments: example.highlighted_segments,
                                 chunks: example.chunks, segmentWhitespace: example.segment_whitespace,
                                 context: example.cultural_context)
            }
            if let description = view.description { Text(markdown(description)).font(.subheadline) }
        }
    }
}
