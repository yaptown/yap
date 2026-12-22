import SwiftUI

struct TranslationChallengeView: View {
    @Environment(BackgroundController.self) private var background
    @Environment(AudioPlayer.self) private var audio
    @Environment(\.reviewScreen!) private var screen
    @Environment(\.reviewHost!) private var host
    @Environment(\.reviewActions!) private var actions
    let sentence: TranslateComprehensibleSentence
    let course: Course
    @State private var text: String
    @State private var state: TranslationState
    @State private var view: TranslationView
    @State private var hasClip: Bool?
    @State private var gradingTask: Task<Void, Never>?
    @State private var focused = false
    @State private var gradesExpanded = false

    init(sentence: TranslateComprehensibleSentence, course: Course, initialState: TranslationState, draft: ChallengeDraft?) {
        self.sentence = sentence
        self.course = course
        let state = initialState
        _state = State(initialValue: state)
        let view = translation_view(state: state, sentence: sentence, course: course)
        _view = State(initialValue: view)
        let draftText: String
        if case let .Translation(text) = draft { draftText = text } else { draftText = "" }
        _text = State(initialValue: view.submission ?? draftText)
    }
    private var storage: PendingReview? {
        guard let scope = actions.pendingReviewKey else { return nil }
        let slot = translation_pending_slot(sentence: sentence, scope: scope, app_version: get_app_version(), review_count: screen.total_reviews)
        return PendingReview(key: slot.key, identity: slot.identity)
    }
    private var editing: Bool { if case .Editing = state.phase { true } else { false } }
    var body: some View {
        ReviewStepScrollView {
            StudyCard(spacing: 20, animated: true, raised: true) {
                if let badge = view.badge { ReviewBadge(text: badge) }
                VStack(alignment: .leading, spacing: 12) {
                    HStack(alignment: .top, spacing: 12) {
                        TranslationSentence(view: view) { send(.WordTapped(index: $0)) }
                            .frame(maxWidth: .infinity).padding(.top, 10)
                        AudioButton(request: sentence.audio, reviewCount: screen.total_reviews, autoplay: !editing && hasClip == false, kind: .prominent)
                    }
                    TappedDefinitionsView(definitions: view.tapped_definitions).equatable()
                }
                answerField
                if editing { ProperNounGroupsView(groups: view.proper_nouns).equatable() }
                if let verdict = view.verdict {
                    SentenceVerdictView(headline: verdict.headline, correctLabel: view.correct_label, correct: verdict.correct_translation,
                        encouragement: verdict.encouragement,
                        explanation: verdict.explanation, error: verdict.autograding_error).equatable()
                    if let section = view.grade_section {
                        GradeSectionDisclosure(title: section.title, isExpanded: $gradesExpanded) {
                            VStack(spacing: 12) {
                                Text(section.subtitle).font(.caption).foregroundStyle(Color.yapMuted)
                                ForEach(Array(section.items.enumerated()), id: \.offset) { index, item in gradeRow(item, index: index) }
                            }
                        }
                    }
                } else if view.is_grading {
                    SentenceVerdictView(headline: nil, correctLabel: view.correct_label, correct: view.correct_translation ?? "").equatable()
                }
                VideoClipView( language: screen.target_language, text: sentence.target_language,
                    reviewCount: screen.total_reviews, autoplay: !editing, available: $hasClip)
                ReviewDefinitionsView(definitions: view.forgotten_definitions).equatable()
            }
            if editing {
                MoviePosterGrid(movies: host.deck.sentence_posters(movie_ids: sentence.movie_titles.map { $0.first }, sentence: sentence.target_language)).equatable()
            }
        } actions: {
            if view.verdict != nil {
                Button { send(.Continue) } label: { Text(view.continue_label).frame(maxWidth: .infinity) }
                    .disabled(!view.can_continue || actions.submitting)
                    .buttonStyle(.borderedProminent).foregroundStyle(Color.yapOnAccent).controlSize(.large)
            } else {
                HStack {
                    Button { submit() } label: { Text(view.submit_label).frame(maxWidth: .infinity) }.disabled(!editing || !translation_can_submit(text: text))
                        .buttonStyle(.borderedProminent).foregroundStyle(Color.yapOnAccent).controlSize(.large)
                    if view.is_grading { Button(L("common-cancel")) { send(.CancelGrading) } }
                }
            }
        } footer: {
            ReportIssueLink(subject: .Translation(sentence))
        }
        .onAppear {
            if let data = storage?.load(Data.self), let saved = try? PendingReview.decode(data, as: TranslationState.self) { state = saved }
            focused = editing
            apply(translation_resume(state: state, sentence: sentence, course: course))
            if let submission = view.submission { text = submission }
        }
        .onDisappear { gradingTask?.cancel() }
        #if DEBUG
        .onChange(of: DebugHarness.shared.commandID) { _, _ in guard DebugHarness.shared.activeScreen == .review else { return }; debugCommand() }
        #endif
    }
    /// The learner's answer on an underline: accent while typing, then the
    /// verdict's tint, with the answer itself green once it's right.
    private var answerField: some View {
        let tone = view.verdict?.headline.tone
        let line = tone?.line ?? (focused ? Color.yapAccent : Color.yapMuted.opacity(0.4))
        return VStack(alignment: .leading, spacing: 8) {
            SectionLabel(text: view.answer_label)
            Group {
                if editing {
                    SubmissionTextView(text: $text, focused: $focused, onSubmit: submit)
                        .overlay(alignment: .topLeading) {
                            if text.isEmpty { Text(view.placeholder).font(.title3).foregroundStyle(Color.yapMuted).allowsHitTesting(false) }
                        }
                } else {
                    Text(view.submission ?? "").font(.title3).foregroundStyle(tone == .Perfect ? Color.yapPositiveForeground : Color.yapText)
                        .frame(maxWidth: .infinity, alignment: .leading).textSelection(.enabled)
                }
            }.padding(.bottom, 4)
            Rectangle().fill(line).frame(height: focused || tone != nil ? 2 : 1)
        }
        .contentShape(Rectangle()).onTapGesture { if editing { focused = true } }
        .animation(.easeOut(duration: 0.2), value: line)
    }
    private func gradeRow(_ item: TranslationGradeItemView, index: Int) -> some View {
        let display = item.label
        let status = item.grade.map { $0 == .Remembered }
        return VStack(alignment: .leading, spacing: 4) {
            Text(display).fontWeight(.semibold)
            Picker(L("transcription-grade-word", ["word": display]), selection: Binding<Int?>(get: { status.map { $0 ? 1 : 0 } }, set: { value in
                if let value { send(.ItemGraded(item_index: UInt64(index), grade: value == 1 ? .Remembered : .Forgot)) }
            })) {
                Text(L("common-forgot")).tag(Int?.some(0))
                Text(L("common-remembered")).tag(Int?.some(1))
            }.pickerStyle(.segmented).controlSize(.small)
        }.font(.subheadline)
    }
    private func send(_ event: TranslationEvent) {
        if case .ItemGraded = event { background.bump(30) }
        if case .CancelGrading = event { gradingTask?.cancel() }
        let step = translation_transition(state: state, event: event, sentence: sentence, course: course)
        if case .WordTapped = event { withAnimation(.easeOut(duration: 0.3)) { apply(step) } } else { apply(step) }
    }
    private func apply(_ step: TranslationStep) {
        let hadGradeSection = view.grade_section != nil
        state = step.state
        view = translation_view(state: state, sentence: sentence, course: course)
        if !hadGradeSection { gradesExpanded = view.grade_section?.open_by_default ?? false }
        if let data = try? PendingReview.encode(state) { storage?.save(data) }
        for effect in step.effects {
            switch effect {
            case let .Autograde(submission):
                background.bump(30)
                focused = false
                gradingTask?.cancel()
                gradingTask = Task { @MainActor in
                    let response = await autograde_translation(challenge_sentence: sentence.target_language, user_sentence: submission,
                        native_translations: sentence.native_translations, literals: sentence.target_language_literals,
                        phrases: sentence.unique_target_language_phrases, access_token: host.accessToken, course: course,
                        gram_definitions: GramDefinitions(value: sentence.gram_definitions_for_lookup), literal_gram_indices: sentence.literal_gram_indices,
                        phrase_definitions: GramDefinitions(value: sentence.phrase_definitions), primary_expression: sentence.primary_expression, primary_literal_indices: sentence.primary_literal_indices,
                        movie_titles: MovieTitles(value: sentence.movie_titles))
                    guard !Task.isCancelled else { return }
                    send(.Graded(response: response))
                    #if DEBUG
                    DebugHarness.log("translation graded: perfect=\(view.verdict?.perfect ?? false)")
                    #endif
                }
            case let .PlaySound(sound):
                switch sound {
                case .AiDoneGrading: audio.playEffect("ai-done-grading")
                case .Success: audio.playEffect("success-1")
                }
            case let .Complete(outcome, tapped, submission, completedAtMs):
                let completed: Bool
                switch outcome {
                case .Perfect: completed = actions.completeTranslationPerfect(sentence.target_language, tapped, completedAtMs)
                case let .Manual(grade): completed = actions.completeTranslationWrong(sentence.target_language, submission, grade, tapped, completedAtMs)
                }
                if completed { background.bump(30); storage?.clear(); audio.stop() }
            }
        }
    }
    private func submit() { send(.Submit(text: text, now_ms: Date().timeIntervalSince1970 * 1000)) }
    #if DEBUG
    private func debugCommand() {
        let command = DebugHarness.shared.command
        if command.hasPrefix("dump-fixture ") {
            var capture = screen
            capture.step = .Challenge(ChallengeView(challenge: .TranslateComprehensibleSentence(sentence), transcription: nil, translation: state, draft: editing ? .Translation(text: text) : nil))
            DebugHarness.dumpFixture(.Review(capture), name: String(command.dropFirst(13)))
        }
        if command.hasPrefix("type "), editing { text = String(command.dropFirst(5)) }
        if command == "type-reference", editing { text = sentence.native_translations.first ?? "" }
        if command == "submit" { submit() }
        if command == "continue" { send(.Continue) }
        if command == "cancel" { send(.CancelGrading) }
        let parts = command.split(separator: " ")
        if parts.count == 2, ["tap", "tap-word"].contains(parts[0]), let index = UInt64(parts[1]) { send(.WordTapped(index: index)) }
        if parts.count == 3, parts[0] == "grade", let index = UInt64(parts[1]), ["forgot", "remembered"].contains(parts[2]) {
            send(.ItemGraded(item_index: index, grade: parts[2] == "remembered" ? .Remembered : .Forgot))
        }
        if command.hasPrefix("toggle-phrase "), let index = Int(command.dropFirst(14)), let items = view.grade_section?.items, items.indices.contains(index) {
            send(.ItemGraded(item_index: UInt64(index), grade: items[index].grade == .Remembered ? .Forgot : .Remembered))
        }
    }
    #endif
}

struct TranslationSentence: View {
    let view: TranslationView
    var onWordTap: ((UInt64) -> Void)?
    private var hasRuby: Bool { view.words.contains { !$0.ruby.isEmpty } }

    var body: some View {
        SentenceFlow(spacing: 0) {
            ForEach(Array(view.chunks.enumerated()), id: \.offset) { _, chunk in
                HStack(spacing: 0) {
                    ForEach(chunk.indices, id: \.self) { index in
                        let word = view.words[Int(index)]
                        let text = HStack(alignment: .lastTextBaseline, spacing: 0) {
                            RubyText(text: word.text, segments: word.ruby, rubyFont: .caption.weight(.medium), reserve: hasRuby)
                            Text(word.whitespace)
                        }
                            .underline(word.tappable, pattern: .dot)
                            .font(.title.bold()).foregroundStyle(tint(word.tint))
                        if word.tappable, let onWordTap {
                            Button { onWordTap(index) } label: { text.frame(minHeight: 44) }.buttonStyle(.plain)
                        } else { text }
                    }
                }
            }
        }
    }

    private func tint(_ tint: TranslationWordTint) -> Color {
        switch tint {
        case .Neutral: .yapText
        case .Obvious: .yapText.opacity(0.45)
        case .Highlighted: .yapHighlight
        case .Perfect, .Remembered: .yapPositiveForeground
        case .Tapped: .yapCautionForeground
        case .Forgot: .yapNegativeForeground
        }
    }
}
