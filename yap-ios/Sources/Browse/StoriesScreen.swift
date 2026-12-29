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

/// Plays a story through Rust's `story` reducer, shared with the web, as a thread of messages.
struct StoryScreen: View {
    @Environment(\.dismiss) private var dismiss
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @Environment(AudioPlayer.self) private var audio
    let session: YapSession
    let deck: Deck
    let id: String
    /// Opened once: a deck that updates mid-story mustn't restart it.
    @State private var state: StoryState?
    @State private var faces: [StoryPortrait: UIImage] = [:]
    @State private var stills = DrawingStills()
    @State private var height: CGFloat = 0
    @State private var focused = false
    var body: some View {
        let view = state.map { story_view(state: $0) }
        ScrollViewReader { scroll in
            ScrollView {
                if let view, let story = state?.story { content(view, story: story) }
            }
            .onGeometryChange(for: CGFloat.self, of: \.size.height) { height = $0 }
            .scrollDismissesKeyboard(.interactively)
            // The player's own words go to the top, and the next scene arrives under them.
            .onChange(of: state?.turns.count) { before, turns in
                guard before != nil else { return }
                audio.stop()
                focused = false
                if turns == 1 { withAnimation(reduceMotion ? nil : .easeInOut) { scroll.scrollTo(0, anchor: .top) } }
            }
            // The keyboard closing makes room under them, so they go up again.
            .onChange(of: [state?.turns.count ?? 0, Int(height)]) { _, now in
                guard now[0] > 1, view?.upcoming != nil else { return }
                withAnimation(reduceMotion ? nil : .easeInOut) { scroll.scrollTo(now[0] - 1, anchor: .top) }
            }
            // Keeps the choices above the keyboard.
            .onChange(of: focused) { _, focused in
                if focused { withAnimation(reduceMotion ? nil : .easeInOut) { scroll.scrollTo("choices", anchor: .bottom) } }
            }
        }
        .safeAreaInset(edge: .bottom, spacing: 0) {
            if let prompt = view?.prompt {
                StoryComposer(prompt: prompt, focused: $focused, send: send)
                    .padding(.horizontal, 12).padding(.vertical, 8).frame(maxWidth: .readableColumn).frame(maxWidth: .infinity)
                    .background(Tokens.palette.card.color).overlay(alignment: .top) { Divider() }
            }
        }
        .background(Tokens.palette.card.color.ignoresSafeArea())
        .navigationTitle(view?.title ?? "").navigationBarTitleDisplayMode(.inline)
        .onAppear {
            guard state == nil else { return }
            if let start = deck.story(id: id) { apply(start) } else { dismiss() }
        }
        .task(id: session.online) { await loadFaces() }
        .task(id: state.map { [$0.turns.count, Int($0.turns.last!.shown)] }) {
            guard let wait = view?.upcoming?.wait_ms, (try? await Task.sleep(for: .milliseconds(Int(wait)))) != nil else { return }
            withAnimation(reduceMotion ? .easeOut(duration: 0.2) : .spring(duration: 0.35, bounce: 0.3)) { send(.NextLine) }
        }
        #if DEBUG
        .onAppear { DebugHarness.shared.activeScreen = .story }
        .onChange(of: DebugHarness.shared.commandID) { _, _ in debugCommand() }
        #endif
    }
    private func content(_ view: StoryView, story: StoryContent) -> some View {
        VStack(alignment: .leading, spacing: 0) {
            VStack(spacing: 16) {
                StoryCover(session: session, course: Course(native_language: story.native_language, target_language: story.language), id: story.id)
                    .clipShape(RoundedRectangle(cornerRadius: 20, style: .continuous))
                VStack(spacing: 4) {
                    Text(view.title).font(.largeTitle.bold()).foregroundStyle(Color.yapText).accessibilityAddTraits(.isHeader)
                    Text(view.title_translation).foregroundStyle(Color.yapMuted)
                }
                if !view.new_words.isEmpty {
                    VStack(alignment: .leading, spacing: 8) {
                        Text(view.new_words_title).font(.subheadline.weight(.semibold)).foregroundStyle(Color.yapMuted).accessibilityAddTraits(.isHeader)
                        SentenceFlow(spacing: 6) {
                            ForEach(view.new_words, id: \.word) { word in
                                Text("\(Text(word.word).fontWeight(.semibold).foregroundStyle(Color.yapText)) \(word.meaning)")
                                    .foregroundStyle(Color.yapMuted).padding(.trailing, 12)
                            }
                        }
                    }.padding(16).background(Color.yapText.opacity(0.04), in: RoundedRectangle(cornerRadius: 16, style: .continuous))
                }
                if let hint = view.tap_hint { Text(hint).font(.subheadline).foregroundStyle(Color.yapMuted) }
            }.multilineTextAlignment(.center).padding(.bottom, 8)
            ForEach(Array(view.turns.enumerated()), id: \.offset) { index, turn in
                let last = index == view.turns.count - 1
                VStack(alignment: .leading, spacing: 6) {
                    if index > 0, let said = view.turns[index - 1].said {
                        Text(said).font(.title3).foregroundStyle(Color.yapOnAccent)
                            .storyBubble(.trailing, fill: Color.yapAccent).padding(.top, 12)
                    }
                    ForEach(Array(turn.lines.enumerated()), id: \.offset) { i, line in
                        StoryMessage(line: line, face: line.speaker?.portrait.flatMap { faces[$0] }) {
                            withAnimation(reduceMotion ? nil : .easeOut(duration: 0.2)) { send(.LineTapped(turn: UInt64(index), line: UInt64(i))) }
                        }
                    }
                    if last, let typing = view.upcoming?.typing {
                        StoryTyping(speaker: typing.speaker, face: typing.speaker?.portrait.flatMap { faces[$0] })
                    }
                    if last, let prompt = view.prompt { StoryChoices(prompt: prompt, send: send).id("choices") }
                    if last, let ending = view.ending { StoryEnding(ending: ending, send: send) { dismiss() } }
                }
                .frame(maxWidth: .infinity, minHeight: last && index > 0 ? height : nil, alignment: .topLeading)
                .id(index)
            }
        }.padding(16).frame(maxWidth: .readableColumn).frame(maxWidth: .infinity)
    }
    /// Fails when offline and never downloaded, so it's tried again once online.
    private func loadFaces() async {
        guard let story = state?.story, let weapon = session.weapon else { return }
        let course = Course(native_language: story.native_language, target_language: story.language)
        for portrait in story.characters.compactMap(\.portrait) where faces[portrait] == nil {
            guard let svg = try? await weapon.story_portrait(course: course, portrait: portrait) else { continue }
            faces[portrait] = await stills.image(svg, size: CGSize(width: 80, height: 80))
        }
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

private extension View {
    /// A message bubble, tucked in at the corner nearest whoever says it.
    func storyBubble(_ side: HorizontalEdge, tail: Bool = true, fill: Color = .clear, border: StrokeStyle? = nil) -> some View {
        let corner: CGFloat = tail ? 6 : 20
        let shape = UnevenRoundedRectangle(topLeadingRadius: side == .leading ? corner : 20, bottomLeadingRadius: 20,
                                           bottomTrailingRadius: side == .trailing ? corner : 20, topTrailingRadius: 20, style: .circular)
        return padding(.horizontal, 16).padding(.vertical, 10)
            .background(fill, in: shape)
            .overlay { if let border { shape.strokeBorder(Color.yapAccent.opacity(0.35), style: border) } }
            .contentShape(shape)
            .padding(side == .leading ? .trailing : .leading, side == .leading ? 0 : 48)
            .frame(maxWidth: .infinity, alignment: side == .leading ? .leading : .trailing)
    }
}

/// Someone else's side of the thread: their face, and their name over the first bubble.
private struct StoryTheirs<Content: View>: View {
    let speaker: StoryCharacter?
    /// Their initial stands in for a crowd, or while the face loads.
    let face: UIImage?
    @ViewBuilder let content: Content
    var body: some View {
        HStack(alignment: .top, spacing: 8) {
            Group {
                if let speaker {
                    Circle().fill(Color.yapMutedSurface)
                        .overlay {
                            if let face { Image(uiImage: face).resizable() }
                            else { Text(speaker.name.prefix(1)).font(.headline).foregroundStyle(Color.yapMuted) }
                        }
                        .clipShape(Circle())
                } else { Color.clear }
            }.frame(width: 40, height: speaker == nil ? 0 : 40).accessibilityHidden(true)
            VStack(alignment: .leading, spacing: 4) {
                if let speaker {
                    Text(speaker.name).font(.footnote.weight(.semibold)).foregroundStyle(Color.yapMuted).padding(.horizontal, 4)
                }
                content.storyBubble(.leading, tail: speaker != nil, fill: Color.yapAccent.opacity(0.07))
            }
        }
    }
}

private struct StoryMessage: View {
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    let line: StoryLineView
    let face: UIImage?
    let translate: () -> Void
    var body: some View {
        Group {
            switch line.side {
            case .Narration: text(hugs: false)
            case .Theirs: StoryTheirs(speaker: line.speaker, face: face) { text(hugs: true) }
            case .Yours: text(hugs: true).storyBubble(.trailing, fill: Color.yapAccent.opacity(0.2))
            }
        }
        // Bubbles in a row from one person sit together.
        .padding(.top, line.side == .Theirs && line.speaker == nil ? 0 : 12)
        .transition(.storyMessage(line.side == .Yours ? .bottomTrailing : .bottomLeading, reduceMotion: reduceMotion))
    }
    private func text(hugs: Bool) -> some View {
        HStack(alignment: .lastTextBaseline, spacing: 4) {
            VStack(alignment: .leading, spacing: 4) {
                StoryText(line: line, hugs: hugs, translate: translate)
                if let translation = line.translation { Text(translation).foregroundStyle(Color.yapMuted) }
            }
            // In the bubble's own margin, so its large target doesn't widen the bubble.
            AudioButton(request: line.audio, reviewCount: 0).font(.subheadline)
                .padding(.vertical, -12).padding(.trailing, -12)
        }
    }
}

/// Someone is typing.
private struct StoryTyping: View {
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    let speaker: StoryCharacter?
    let face: UIImage?
    var body: some View {
        StoryTheirs(speaker: speaker, face: face) {
            Image(systemName: "ellipsis").font(.title2.bold()).symbolEffect(.variableColor.iterative, isActive: !reduceMotion)
                .foregroundStyle(Color.yapMuted).frame(height: 28)
        }
        .padding(.top, speaker == nil ? 0 : 12)
        .accessibilityHidden(true)
        // What they were typing takes its place.
        .transition(.asymmetric(insertion: .storyMessage(.bottomLeading, reduceMotion: reduceMotion), removal: .identity))
    }
}

private extension AnyTransition {
    static func storyMessage(_ anchor: UnitPoint, reduceMotion: Bool) -> AnyTransition {
        reduceMotion ? .opacity : .scale(scale: 0.85, anchor: anchor).combined(with: .opacity)
    }
}

/// What the player could say, as the bubbles it would become.
private struct StoryChoices: View {
    let prompt: StoryPromptView
    let send: (StoryEvent) -> Void
    var body: some View {
        VStack(alignment: .trailing, spacing: 8) {
            Text(prompt.title).font(.footnote.weight(.semibold)).foregroundStyle(Color.yapMuted).padding(.horizontal, 4).accessibilityAddTraits(.isHeader)
            ForEach(Array(prompt.choices.enumerated()), id: \.offset) { index, choice in
                let label = VStack(alignment: .leading, spacing: 2) {
                    Text(choice.text)
                    if let answer = choice.answer { Text(answer).font(.title3.weight(.semibold)) }
                }.multilineTextAlignment(.leading).foregroundStyle(Color.yapText)
                if prompt.choices_tappable {
                    Button { send(.ChoiceTapped(choice: UInt64(index))) } label: { label.storyBubble(.trailing, border: StrokeStyle(lineWidth: 2)) }.buttonStyle(.plain)
                } else {
                    label.storyBubble(.trailing, border: StrokeStyle(lineWidth: 1.5, dash: [5, 4])).accessibilityElement(children: .combine)
                }
            }
            if let answers = prompt.show_answers_label {
                Button { send(.ShowAnswers) } label: {
                    Text(answers).font(.subheadline.weight(.medium)).underline().foregroundStyle(Color.yapMuted)
                        .padding(.horizontal, 4).frame(minHeight: 44).contentShape(Rectangle())
                }.buttonStyle(.plain)
            }
        }
        .frame(maxWidth: .infinity, alignment: .trailing).padding(.top, 24)
        .transition(.opacity)
    }
}

/// Where the player types, kept at the bottom of the thread like a messenger's.
private struct StoryComposer: View {
    let prompt: StoryPromptView
    @Binding var focused: Bool
    let send: (StoryEvent) -> Void
    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            if let status = prompt.status { Text(status).font(.subheadline).foregroundStyle(Color.yapMuted).padding(.horizontal, 4) }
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
                    .background(Color.yapMutedSurface, in: RoundedRectangle(cornerRadius: 22, style: .continuous))
                    .contentShape(Rectangle()).onTapGesture { focused = true }
                Button { send(.Submit) } label: {
                    Group {
                        if prompt.editable { Image(systemName: "arrow.up").font(.headline) } else { ProgressView().tint(Color.yapOnAccent) }
                    }.foregroundStyle(Color.yapOnAccent).frame(width: 44, height: 44).background(Color.yapAccent, in: Circle())
                }.buttonStyle(.plain).disabled(!prompt.can_send).opacity(prompt.can_send ? 1 : 0.5).accessibilityLabel(prompt.send_label)
            }
        }
        .onChange(of: prompt.status) { _, status in
            if let status { AccessibilityNotification.Announcement(status).post() }
        }
    }
}

private struct StoryEnding: View {
    let ending: StoryEndingView
    let send: (StoryEvent) -> Void
    let done: () -> Void
    var body: some View {
        VStack(spacing: 16) {
            HStack(spacing: 16) {
                Capsule().fill(Color.yapBorder).frame(height: 1)
                Text(ending.title).font(.title3.bold()).foregroundStyle(Color.yapText).fixedSize().accessibilityAddTraits(.isHeader)
                Capsule().fill(Color.yapBorder).frame(height: 1)
            }
            VStack(spacing: 8) {
                Button(action: done) { Text(ending.done_label).frame(maxWidth: .infinity) }
                    .buttonStyle(.borderedProminent).foregroundStyle(Color.yapOnAccent)
                Button { send(.BackToChoice) } label: { Text(ending.back_label).frame(maxWidth: .infinity) }.buttonStyle(.bordered)
                Button { send(.Restart) } label: { Text(ending.restart_label).frame(maxWidth: .infinity) }.buttonStyle(.borderless)
            }.controlSize(.large).frame(maxWidth: 320)
        }.frame(maxWidth: .infinity).padding(.top, 40)
            .transition(.opacity)
    }
}
