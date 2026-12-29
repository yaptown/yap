import SwiftUI

enum CourseRoute: Hashable {
    case review, stats, dictionary(searching: Bool = false), due, yourCards, assumedKnown, settings, books, stories
    case book(String), story(String)
}

struct CourseHome: View {
    @Environment(AudioPlayer.self) private var audio
    let deck: Deck
    let session: YapSession
    let auth: AuthStore
    let startingFresh: Bool?
    let historyKnown: Bool
    @State private var path: [CourseRoute] = [.review]
    @State private var review: ReviewModel
    /// Home's search bar zooms into the dictionary.
    @Namespace private var dictionarySearch
    #if DEBUG
    @State private var debugClip: String?
    @State private var debugClipAvailable: Bool?
    #endif
    init(deck: Deck, session: YapSession, auth: AuthStore, startingFresh: Bool?, historyKnown: Bool) {
        self.deck = deck; self.session = session; self.auth = auth; self.startingFresh = startingFresh; self.historyKnown = historyKnown
        _review = State(initialValue: ReviewModel(deck: deck, session: session, auth: auth, startingFresh: startingFresh, historyKnown: historyKnown))
        #if DEBUG
        if case .Home = DebugHarness.shared.fixture { _path = State(initialValue: []) }
        #endif
    }
    var body: some View {
        NavigationStack(path: $path) {
            homeScreen
                .containerBackground(.clear, for: .navigation)
                .navigationDestination(for: CourseRoute.self) { route in
                    Group {
                        switch route {
                        case .review: reviewScreen
                        case .stats: StatsScreen(review: review, open: navigate)
                        case let .dictionary(searching):
                            DictionaryScreen(session: session, searching: searching)
                                .navigationTransition(.zoom(sourceID: DictionarySearchBar.id, in: dictionarySearch))
                        case .books: BooksScreen(session: session, language: deck.get_target_language(), nativeLanguage: deck.get_native_language())
                        case let .book(slug): BookReaderScreen(session: session, language: deck.get_target_language(), nativeLanguage: deck.get_native_language(), slug: slug)
                        case .stories: StoriesScreen(session: session, deck: deck)
                        case let .story(id): StoryScreen(session: session, deck: deck, id: id)
                        case .due: DueWordsScreen(review: review)
                        case .yourCards: YourCardsScreen(review: review)
                        case .assumedKnown: AssumedKnownScreen(review: review, session: session)
                        case .settings: SettingsScreen(session: session)
                        }
                    }.containerBackground(.clear, for: .navigation)
                }
                // Pushed rather than a sheet: a card sliding up over the animated
                // background looks out of place, a new screen doesn't.
                .navigationDestination(isPresented: Binding(get: { session.choosingCourse }, set: { session.choosingCourse = $0; if !$0 { session.onboardingCourse = nil } })) {
                    CoursePickerView(session: session) { session.choosingCourse = false }
                }
        }
        // The shell, not Review's visibility, owns background readiness.
        .onAppear { review.start() }
        // Leaving a route drops any browsed-but-uncommitted curriculum, as web's page state does.
        .onChange(of: path) { _, _ in audio.stop(); session.curriculumDraft = nil; review.refresh() }
        .onDisappear { review.stop(); audio.stop() }
        .onChange(of: auth.needsDisplayName) { _, _ in review.refresh() }
        .onChange(of: PushNotifications.shared.promptInputs) { _, _ in review.refresh() }
        .onChange(of: auth.accessToken) { _, _ in review.refresh(); review.restartPrefetch() }
        .onChange(of: session.online) { _, _ in review.refresh(); review.restartPrefetch() }
        .onChange(of: historyKnown) { _, known in review.historyKnown = known }
        .onChange(of: ObjectIdentifier(deck)) { _, _ in
            let before = review.currentChallenge
            review.replace(deck: deck, startingFresh: startingFresh)
            if review.currentChallenge != before { audio.stop() }
        }
        .overlay(alignment: .top) { VoiceActorBanner() }
        #if DEBUG
        .sheet(isPresented: Binding(get: { debugClip != nil }, set: { if !$0 { debugClip = nil } })) {
            if let text = debugClip {
                VStack(spacing: 20) {
                    Text(text)
                    VideoClipView( language: deck.get_target_language(), text: text,
                        reviewCount: deck.get_total_reviews(), available: $debugClipAvailable)
                    Button("Done") { debugClip = nil }
                }.padding()
            }
        }
        .onChange(of: DebugHarness.shared.commandID) { _, _ in
            guard DebugHarness.shared.fixture == nil else { return }
            let command = DebugHarness.shared.command
            if command.hasPrefix("book ") { navigate(.book(String(command.dropFirst(5)))) }
            if command.hasPrefix("story ") { navigate(.story(String(command.dropFirst(6)))) }
            if command.hasPrefix("clip-text ") { audio.stop(); debugClipAvailable = nil; debugClip = String(command.dropFirst(10)) }
            if command == "clip-close" { debugClip = nil }
            if command.hasPrefix("tab ") {
                switch command.dropFirst(4).lowercased() {
                case "home": path = []
                case "learn", "review": navigate(.review)
                case "stats": navigate(.stats)
                case "dictionary": navigate(.dictionary())
                case "books": navigate(.books)
                case "stories": navigate(.stories)
                case "due": navigate(.due)
                case "your-cards": navigate(.yourCards)
                case "assumed-known": navigate(.assumedKnown)
                case "settings": navigate(.settings)
                default: break
                }
            }
            if DebugHarness.shared.activeScreen == .review, command.hasPrefix("audio-text ") {
                let request = AudioRequest(request: TtsRequest(text: String(command.dropFirst(11)), language: deck.get_target_language(), is_ssml: false, instructions: nil, speed: 1, verification_hints: [], voice: nil), provider: .Google)
                Task {
                    do { try await audio.play(request: request, accessToken: session.accessToken()) }
                    catch { DebugHarness.log("audio-text failed: \(error)") }
                }
            }
            if command == "status" { DebugHarness.log("screen=\(DebugHarness.shared.activeScreen.rawValue) audioPlaying=\(audio.isPlaying)") }
        }
        #endif
        .environment(\.reviewHost, review.host)
        .environment(\.reviewActions, actions)
    }
    private var actions: ReviewActions { review.actions }
    @ViewBuilder private var homeScreen: some View {
        #if DEBUG
        if case let .Home(view) = DebugHarness.shared.fixture {
            fixtureScreen(.Home(view))
        } else {
            HomeScreen(review: review, navigate: navigate, searchTransition: dictionarySearch, isVisible: path.isEmpty)
        }
        #else
        HomeScreen(review: review, navigate: navigate, searchTransition: dictionarySearch, isVisible: path.isEmpty)
        #endif
    }
    @ViewBuilder private var reviewScreen: some View {
        #if DEBUG
        if let fixture = DebugHarness.shared.fixture {
            fixtureScreen(fixture)
        } else {
            liveReview
        }
        #else
        liveReview
        #endif
    }
    #if DEBUG
    private func fixtureScreen(_ fixture: Fixture) -> some View {
        Group {
            switch fixture {
            case let .Review(view): ReviewScreen(view: view)
            case let .Home(view): HomeScreen(review: review, navigate: { _ in }, searchTransition: dictionarySearch, view: view)
            case let .Stats(view): StatsScreen(review: review, open: { _ in }, view: view)
            case let .Due(view): DueWordsScreen(review: review, view: view)
            case let .YourCards(view): YourCardsScreen(review: review, view: view)
            case let .AssumedKnown(view): AssumedKnownScreen(review: review, session: session, view: view)
            }
        }
        .environment(\.reviewActions, ReviewActions.inert)
        .allowsHitTesting(isReviewFixture(fixture))
        .onAppear { DebugHarness.log("fixture rendered \(DebugHarness.shared.fixtureName)") }
    }
    private func isReviewFixture(_ fixture: Fixture) -> Bool {
        if case .Review = fixture { return true }
        return false
    }
    #endif
    @ViewBuilder private var liveReview: some View {
        if let view = review.view {
            ReviewScreen(view: view)
            #if DEBUG
                .onChange(of: DebugHarness.shared.commandID) { _, _ in
                    guard DebugHarness.shared.activeScreen == .review else { return }
                    review.handleDebugCommand()
                }
            #endif
        } else {
            ProgressView()
        }
    }
    private func navigate(_ route: CourseRoute) {
        audio.stop()
        // Every top-level page returns directly to Home, including Stats → Due.
        path = [route]
    }

}
