import AVFAudio
import SwiftUI

struct StoriesScreen: View {
    @Environment(\.dynamicTypeSize) private var typeSize
    @Environment(\.horizontalSizeClass) private var sizeClass
    let session: YapSession
    let deck: Deck
    /// Waits for the finished stories, so they don't jump to the end once they're known.
    @State private var view: StoriesScreenView?
    @State private var stills = DrawingStills()
    var body: some View {
        let columns = typeSize.isAccessibilitySize ? 1 : sizeClass == .regular ? 3 : 2
        let course = Course(native_language: deck.get_native_language(), target_language: deck.get_target_language())
        ScrollView {
            LazyVGrid(columns: Array(repeating: GridItem(.flexible(), spacing: 16), count: columns), spacing: 16) {
                ForEach(view?.stories ?? [], id: \.id) { story in
                    NavigationLink(value: CourseRoute.story(story.id)) {
                        StoryCard(story: story, session: session, course: course, stills: stills)
                    }.buttonStyle(.plain)
                }
            }.padding(20).frame(maxWidth: 896).frame(maxWidth: .infinity)
        }.navigationTitle(view?.title ?? "")
            // Runs again on the way back from a story, which may have been finished.
            .task(id: ObjectIdentifier(deck)) {
                guard let finished = try? await session.weapon?.finished_stories(language: course.target_language) else { return }
                view = deck.stories_screen_view(finished: finished)
            }
            #if DEBUG
            .onAppear { DebugHarness.shared.activeScreen = .stories }
            .onChange(of: DebugHarness.shared.commandID) { _, _ in
                guard DebugHarness.shared.activeScreen == .stories, DebugHarness.shared.command == "status" else { return }
                DebugHarness.log("stories \(view?.stories.map { "\($0.id): \($0.endings_label ?? $0.known_label)" } ?? [])")
            }
            #endif
    }
}

private struct StoryCard: View {
    let story: StoryCardView
    let session: YapSession
    let course: Course
    let stills: DrawingStills
    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            StoryCover(session: session, course: course, id: story.id, stills: stills)
            VStack(alignment: .leading, spacing: 4) {
                Text(story.title).font(.headline).foregroundStyle(Color.yapText)
                Text(story.title_translation).font(.subheadline).foregroundStyle(Color.yapMuted)
                Spacer(minLength: 8)
                Text(story.endings_label ?? story.known_label).font(.caption.monospacedDigit()).foregroundStyle(Color.yapMuted)
            }.multilineTextAlignment(.leading).padding(12)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading).raisedCardSurface()
        .accessibilityElement(children: .combine)
    }
}

/// The story's cover. Its space is held, tinted, until the course's drawings are here.
private struct StoryCover: View {
    let session: YapSession
    let course: Course
    let id: String
    /// Draws it still, for a list; otherwise it moves.
    var stills: DrawingStills?
    @State private var still: UIImage?
    @State private var svg: String?
    var body: some View {
        Color.yapText.opacity(still == nil && svg == nil ? 0.05 : 0).aspectRatio(8 / 5, contentMode: .fit)
            // As wide as it can be, even where a taller card beside it stretches this one.
            .fixedSize(horizontal: false, vertical: true)
            .overlay {
                if let still { Image(uiImage: still).resizable() }
                if let svg { Drawing(svg: svg) }
            }
            .accessibilityHidden(true)
            // Fails when offline and never downloaded, so it's tried again once online.
            .task(id: session.online) {
                guard still == nil, svg == nil,
                      let cover = try? await session.weapon?.story_cover(course: course, story: id) else { return }
                if let stills { still = await stills.image(cover) } else { svg = cover }
            }
    }
}

/// Plays a story through Rust's `story` reducer, shared with the web.
struct StoryScreen: View {
    @Environment(\.dismiss) private var dismiss
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    let session: YapSession
    let deck: Deck
    let id: String
    /// Opened once: a deck that updates mid-story mustn't restart it.
    @State private var state: StoryState?
    @State private var speech = StorySpeech()
    var body: some View {
        ScrollViewReader { scroll in
            ScrollView {
                if let state { content(story_view(state: state), story: state.story) }
            }
            .scrollDismissesKeyboard(.interactively)
            .onChange(of: state?.turns.count) { before, turns in
                guard before != nil, let turns else { return }
                speech.stop()
                withAnimation(reduceMotion ? nil : .easeInOut) { scroll.scrollTo(turns - 1, anchor: .top) }
            }
        }
        .navigationTitle(state?.story.title ?? "")
        .onDisappear { speech.stop() }
        .onAppear {
            guard state == nil else { return }
            if let start = deck.story(id: id) { apply(start) } else { dismiss() }
        }
        #if DEBUG
        .onAppear { DebugHarness.shared.activeScreen = .story }
        .onChange(of: DebugHarness.shared.commandID) { _, _ in debugCommand() }
        #endif
    }
    private func content(_ view: StoryView, story: StoryContent) -> some View {
        VStack(alignment: .leading, spacing: 24) {
            StoryCover(session: session, course: Course(native_language: story.native_language, target_language: story.language), id: story.id)
                .clipShape(RoundedRectangle(cornerRadius: 16, style: .continuous))
            VStack(alignment: .leading, spacing: 4) {
                Text(view.title).font(.largeTitle.bold()).foregroundStyle(Color.yapText).accessibilityAddTraits(.isHeader)
                Text(view.title_translation).foregroundStyle(Color.yapMuted)
            }
            if !view.new_words.isEmpty {
                VStack(alignment: .leading, spacing: 8) {
                    Text(view.new_words_title).font(.subheadline.weight(.semibold)).foregroundStyle(Color.yapText).accessibilityAddTraits(.isHeader)
                    Grid(alignment: .leadingFirstTextBaseline, horizontalSpacing: 16, verticalSpacing: 4) {
                        ForEach(view.new_words, id: \.word) { word in
                            GridRow {
                                Text(word.word).fontWeight(.medium).foregroundStyle(Color.yapText)
                                Text(word.meaning).foregroundStyle(Color.yapMuted)
                            }
                        }
                    }
                }
            }
            if let hint = view.tap_hint { Text(hint).font(.subheadline).foregroundStyle(Color.yapMuted) }
            ForEach(Array(view.turns.enumerated()), id: \.offset) { index, turn in
                VStack(alignment: .leading, spacing: 12) {
                    ForEach(Array(turn.lines.enumerated()), id: \.offset) { i, line in
                        StoryBubble(line: line, controls: view.controls, speech: speech, key: "\(index):\(i)") {
                            send(.LineTapped(turn: UInt64(index), line: UInt64(i)))
                        }
                        .fadeIn(duration: reduceMotion ? 0 : 0.24, delay: Double(min(i, 8)) * 0.14)
                    }
                    if let said = turn.said {
                        VStack(alignment: .leading, spacing: 4) {
                            Text(view.controls.reply).font(.caption.weight(.semibold)).opacity(0.8)
                            Text(said).font(.title3)
                        }.foregroundStyle(Color.yapOnAccent)
                            .padding(.horizontal, 16).padding(.vertical, 8)
                            .background(Color.yapAccent, in: UnevenRoundedRectangle(
                                topLeadingRadius: 16, bottomLeadingRadius: 16, bottomTrailingRadius: 4, topTrailingRadius: 16, style: .continuous))
                            .padding(.leading, 48).frame(maxWidth: .infinity, alignment: .trailing)
                    }
                }.id(index)
            }
            if let prompt = view.prompt { StoryPrompt(prompt: prompt, send: send) }
            if let ending = view.ending { StoryEnding(ending: ending, send: send) { dismiss() } }
        }.padding(20).frame(maxWidth: .readableColumn).frame(maxWidth: .infinity)
    }
    private func send(_ event: StoryEvent) {
        guard let state else { return }
        apply(story_transition(state: state, event: event))
    }
    private func apply(_ step: StoryStep) {
        state = step.state
        for effect in step.effects {
            switch effect {
            case let .Finished(story, ending):
                Task { try? await session.weapon?.finish_story(language: step.state.story.language, story: story, ending: ending) }
            case let .Match(request):
                Task {
                    do { send(.Matched(reply: try await match_story_choice(request: request, access_token: session.accessToken()))) }
                    catch { send(.MatchFailed) }
                }
            }
        }
    }
    #if DEBUG
    private func debugCommand() {
        guard DebugHarness.shared.activeScreen == .story, let state else { return }
        let command = DebugHarness.shared.command
        let numbers = command.split(separator: " ").compactMap { UInt64($0) }
        if command.hasPrefix("say ") { send(.DraftChanged(text: String(command.dropFirst(4)))); send(.Submit) }
        if command.hasPrefix("line "), numbers.count == 2 { send(.LineTapped(turn: numbers[0], line: numbers[1])) }
        if command.hasPrefix("choice "), numbers.count == 1 { send(.ChoiceTapped(choice: numbers[0])) }
        switch command {
        case "answers": send(.ShowAnswers)
        case "back": send(.BackToChoice)
        case "restart": send(.Restart)
        case "status": DebugHarness.log("story turns=\(state.turns.map(\.scene)) status=\(state.status) draft=\(state.draft)")
        default: break
        }
    }
    #endif
}

@MainActor @Observable
private final class StorySpeech: NSObject, AVSpeechSynthesizerDelegate {
    private let synth = AVSpeechSynthesizer()
    private var request: AVSpeechUtterance?
    private(set) var playing: String?
    private(set) var failed: String?

    func stop() {
        request = nil
        playing = nil
        failed = nil
        synth.stopSpeaking(at: .immediate)
    }

    func toggle(_ key: String, line: StoryLineView) {
        let wasPlaying = playing == key
        stop()
        guard !wasPlaying else { return }
        let voices = AVSpeechSynthesisVoice.speechVoices()
            .filter { !$0.voiceTraits.contains(.isNoveltyVoice) && !$0.voiceTraits.contains(.isPersonalVoice) }
            .sorted { $0.quality.rawValue > $1.quality.rawValue }
        let plan = story_voice(language: line.language, role: line.speaker?.voice ?? 0, locales: voices.map(\.language))
        guard let voice = plan.index.map({ voices[Int($0)] }) ?? AVSpeechSynthesisVoice(language: plan.locale) else {
            failed = key
            return
        }
        let utterance = AVSpeechUtterance(string: line.text)
        utterance.voice = voice
        utterance.pitchMultiplier = plan.pitch
        request = utterance
        playing = key
        synth.delegate = self
        synth.speak(utterance)
    }

    nonisolated func speechSynthesizer(_ synthesizer: AVSpeechSynthesizer, didFinish utterance: AVSpeechUtterance) {
        complete(ObjectIdentifier(utterance))
    }
    nonisolated func speechSynthesizer(_ synthesizer: AVSpeechSynthesizer, didCancel utterance: AVSpeechUtterance) {
        complete(ObjectIdentifier(utterance))
    }
    private nonisolated func complete(_ id: ObjectIdentifier) {
        Task { @MainActor in
            guard request.map(ObjectIdentifier.init) == id else { return }
            request = nil
            playing = nil
        }
    }
}

private struct StoryBubble: View {
    let line: StoryLineView
    let controls: StoryControls
    let speech: StorySpeech
    let key: String
    let translate: () -> Void

    var body: some View {
        let playing = speech.playing == key
        HStack(alignment: .top, spacing: 8) {
            if let speaker = line.speaker {
                Text(speaker.portrait).font(.title2).frame(width: 40, height: 40)
                    .background(Tokens.palette.card.color, in: Circle())
                    .overlay(Circle().strokeBorder(Color.yapBorder)).accessibilityHidden(true)
            }
            VStack(alignment: .leading, spacing: 4) {
                HStack(spacing: 4) {
                    Text(line.speaker?.label ?? controls.narrator).font(.subheadline.weight(.semibold))
                    Spacer(minLength: 0)
                    Button(action: translate) {
                        Image(systemName: "translate").frame(width: 44, height: 44).contentShape(Rectangle())
                    }.accessibilityLabel(controls.translate)
                    Button { speech.toggle(key, line: line) } label: {
                        Image(systemName: playing ? "stop.fill" : "speaker.wave.2.fill")
                            .frame(width: 44, height: 44).contentShape(Rectangle())
                    }.accessibilityLabel(playing ? controls.stop : controls.play)
                }.buttonStyle(.plain).foregroundStyle(Color.yapMuted)
                StoryText(line: line)
                if let translation = line.translation {
                    Divider().padding(.vertical, 4)
                    Text(translation).foregroundStyle(Color.yapMuted)
                }
                if speech.failed == key { Text(controls.unavailable).font(.footnote).foregroundStyle(Color.yapMuted) }
            }
            .padding(.horizontal, 16).padding(.bottom, 12).padding(.top, 4)
            .background {
                let shape = UnevenRoundedRectangle(topLeadingRadius: line.speaker == nil ? 16 : 4,
                    bottomLeadingRadius: 16, bottomTrailingRadius: 16, topTrailingRadius: 16, style: .continuous)
                shape.fill(Tokens.palette.card.color.opacity(line.speaker == nil ? 0.85 : 1))
                    .overlay(shape.strokeBorder(Color.yapBorder.opacity(0.65)))
                    .shadow(color: .black.opacity(0.06), radius: 2, y: 1)
            }
        }
    }
}

private struct StoryPrompt: View {
    let prompt: StoryPromptView
    let send: (StoryEvent) -> Void
    @State private var focused = false
    var body: some View {
        StudyCard(spacing: 16, raised: true, inset: 20) {
            Text(prompt.title).font(.headline).foregroundStyle(Color.yapText).accessibilityAddTraits(.isHeader)
            VStack(alignment: .leading, spacing: 12) {
                ForEach(Array(prompt.choices.enumerated()), id: \.offset) { index, choice in
                    if prompt.choices_tappable {
                        Button { send(.ChoiceTapped(choice: UInt64(index))) } label: {
                            label(choice).padding(12).frame(maxWidth: .infinity, alignment: .leading).insetSurface().contentShape(Rectangle())
                        }.buttonStyle(.plain)
                    } else {
                        HStack(alignment: .firstTextBaseline, spacing: 12) {
                            Text("•").foregroundStyle(Color.yapMuted).accessibilityHidden(true)
                            label(choice)
                        }.accessibilityElement(children: .combine)
                    }
                }
            }
            HStack(alignment: .bottom, spacing: 8) {
                SubmissionTextView(text: Binding(get: { prompt.draft }, set: { send(.DraftChanged(text: $0)) }), focused: $focused,
                                   label: prompt.placeholder, editable: prompt.editable, autocorrects: false) { send(.Submit) }
                    .overlay(alignment: .topLeading) {
                        if prompt.draft.isEmpty {
                            Text(prompt.placeholder).font(.title3).foregroundStyle(Color.yapMuted).lineLimit(1).minimumScaleFactor(0.7)
                                .allowsHitTesting(false).accessibilityHidden(true)
                        }
                    }
                    .padding(.horizontal, 16).padding(.vertical, 10)
                    .insetSurface(cornerRadius: 22)
                    .contentShape(Rectangle()).onTapGesture { focused = true }
                Button { send(.Submit) } label: {
                    Group {
                        if prompt.editable { Image(systemName: "arrow.up").font(.headline) } else { ProgressView().tint(Color.yapOnAccent) }
                    }.foregroundStyle(Color.yapOnAccent).frame(width: 44, height: 44).background(Color.yapAccent, in: Circle())
                }.buttonStyle(.plain).disabled(!prompt.can_send).opacity(prompt.can_send ? 1 : 0.5).accessibilityLabel(prompt.send_label)
            }
            if let status = prompt.status { Text(status).font(.subheadline).foregroundStyle(Color.yapMuted) }
            if let answers = prompt.show_answers_label {
                Button(answers) { send(.ShowAnswers) }.buttonStyle(.plain).font(.subheadline.weight(.medium)).foregroundStyle(Color.yapMuted)
            }
        }
        .onChange(of: prompt.status) { _, status in
            if let status { AccessibilityNotification.Announcement(status).post() }
        }
    }
    private func label(_ choice: StoryChoiceView) -> some View {
        VStack(alignment: .leading, spacing: 4) {
            Text(choice.text).foregroundStyle(Color.yapText)
            if let answer = choice.answer { Text(answer).foregroundStyle(Color.yapMuted) }
        }.multilineTextAlignment(.leading)
    }
}

private struct StoryEnding: View {
    let ending: StoryEndingView
    let send: (StoryEvent) -> Void
    let done: () -> Void
    var body: some View {
        StudyCard(alignment: .center, spacing: 16, raised: true, inset: 20) {
            Text(ending.title).font(.title2.bold()).foregroundStyle(Color.yapText).accessibilityAddTraits(.isHeader)
            VStack(spacing: 8) {
                Button(action: done) { Text(ending.done_label).frame(maxWidth: .infinity) }
                    .buttonStyle(.borderedProminent).foregroundStyle(Color.yapOnAccent)
                Button { send(.BackToChoice) } label: { Text(ending.back_label).frame(maxWidth: .infinity) }.buttonStyle(.bordered)
                Button { send(.Restart) } label: { Text(ending.restart_label).frame(maxWidth: .infinity) }.buttonStyle(.borderless)
            }.controlSize(.large).frame(maxWidth: 320)
        }
    }
}
