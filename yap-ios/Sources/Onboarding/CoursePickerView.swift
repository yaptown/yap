import SwiftUI

struct CoursePickerView: View {
    @Environment(AuthStore.self) private var auth
    @Environment(AuthSheet.self) private var authSheet
    let session: YapSession
    var onSelected: () -> Void = {}
    @State private var native: Language = .English
    @State private var showAbout = false
    @Environment(\.dynamicTypeSize) private var typeSize
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    private var showWelcome: Bool { !session.choosingCourse && auth.userId == nil }
    private var courses: [Course] { get_available_courses() }
    private var natives: [Language] { Array(Set(courses.map(\.native_language))).sorted { String(describing: $0) < String(describing: $1) } }
    private var onboarded: [Language] {
        switch session.deckSelection {
        case let .noLanguageSelected(languages, _), let .languageSelected(_, _, languages, _): languages
        case .loading: []
        }
    }
    private var current: Course? {
        if case let .languageSelected(course, _, _, _) = session.deckSelection, session.choosingCourse { course } else { nil }
    }
    private var targets: [Course] { courses.filter { $0.native_language == native } }
    var body: some View {
        Group {
            if let course = session.onboardingCourse {
                OnboardingFlowView(session: session, course: course, hasHeardAbout: session.onboardingHasHeardAbout) {
                    session.onboardingCourse = nil; onSelected()
                }.id(course)
            } else {
                ScrollViewReader { reader in
                    ScrollView {
                        VStack(spacing: 24) {
                            if showWelcome {
                                WelcomeView { startLearning(reader) }
                                Divider()
                            }
                            VStack(spacing: 14) {
                                Text(L("course-picker-view-what-language-will-you-speak-next"))
                                    .font(.system(.largeTitle, design: .rounded, weight: .black))
                                    .multilineTextAlignment(.center).accessibilityAddTraits(.isHeader)
                                nativePicker
                            }.id("courses")
                            if let current {
                                resumeCard(current)
                                divider(L("course-picker-or-choose-a-different-language"))
                            }
                            ForEach([CourseMaturity.Stable, .Beta, .Alpha], id: \.self) { maturity in
                                let section = targets.filter { get_language_metadata(language: $0.target_language).status == maturity }
                                if !section.isEmpty {
                                    VStack(spacing: 16) {
                                        if maturity != .Stable {
                                            divider(maturity == .Beta ? L("course-picker-beta-languages") : L("course-picker-alpha-languages"))
                                        }
                                        LazyVGrid(columns: [GridItem(.adaptive(minimum: typeSize.isAccessibilitySize ? 280 : 132), spacing: 12)], spacing: 12) {
                                            ForEach(section, id: \.self, content: tile)
                                        }
                                    }
                                }
                            }
                            Text(L("course-picker-yap-town-is-great-for-beginner-and-intermediate-students"))
                                .font(.subheadline).foregroundStyle(Color.yapMuted).multilineTextAlignment(.center)
                        }.padding(16).frame(maxWidth: 768).frame(maxWidth: .infinity)
                    }
                    #if DEBUG
                    .onChange(of: DebugHarness.shared.commandID) { _, _ in
                        switch DebugHarness.shared.command {
                        case "start-learning": startLearning(reader)
                        case "about": showAbout = true
                        default: break
                        }
                    }
                    #endif
                }
                .navigationTitle(showWelcome ? "Yap.Town" : L("course-picker-view-choose-a-course"))
                .navigationBarTitleDisplayMode(.inline)
                .navigationDestination(isPresented: $showAbout) { AboutView() }
            }
        }
        .containerBackground(.clear, for: .navigation)
        .toolbar {
            ToolbarItem(placement: .topBarLeading) {
                if showWelcome && session.onboardingCourse == nil {
                    Button(L("common-about")) { showAbout = true }
                }
            }
            ToolbarItem(placement: .topBarTrailing) {
                if auth.userId == nil && !session.choosingCourse {
                    Button(account_copy().sign_in_action) { authSheet.present(tab: .signIn) }
                }
            }
        }
        .onAppear {
            let code = Locale.current.language.languageCode?.identifier
            native = natives.first { get_language_metadata(language: $0).iso6391 == code } ?? natives.first ?? .English
        }
        #if DEBUG
        .onChange(of: DebugHarness.shared.commandID) { _, _ in
            let command = DebugHarness.shared.command
            guard session.onboardingCourse == nil else { return }
            if command == "status" { DebugHarness.log("courses: " + targets.enumerated().map { "\($0.offset)=\($0.element.target_language)\(onboarded.contains($0.element.target_language) ? " (Resume)" : "")" }.joined(separator: ", ")) }
            if command.hasPrefix("choose "), let i = Int(command.dropFirst(7)), targets.indices.contains(i) { select(targets[i]) }
        }
        #endif
    }
    private func startLearning(_ reader: ScrollViewProxy) {
        withAnimation(reduceMotion ? nil : .easeInOut) { reader.scrollTo("courses", anchor: .top) }
    }

    private var nativePicker: some View {
        HStack(spacing: 8) {
            Text(L("course-picker-native-language")).font(.subheadline.bold())
            Picker(L("course-picker-view-native-language"), selection: $native) {
                ForEach(natives, id: \.self) { language in
                    let metadata = get_language_metadata(language: language)
                    Text(metadata.native_name).tag(language)
                }
            }
            .pickerStyle(.menu).padding(.horizontal, 4)
            .background(Tokens.palette.card.color.opacity(0.75), in: Capsule())
        }
    }

    private func tile(_ course: Course) -> some View {
        let name = get_language_name(language: course.target_language)
        return Button { select(course) } label: {
            VStack(spacing: 8) {
                icon(course, size: 84)
                VStack(spacing: 2) {
                    Text(name.name).font(.headline.bold()).foregroundStyle(Color.yapText)
                    if let variant = name.variant {
                        Text(variant).font(.subheadline).foregroundStyle(Color.yapMuted)
                    }
                }.frame(minHeight: 44)
            }
            .multilineTextAlignment(.center).padding(.horizontal, 6).padding(.vertical, 14)
            .frame(maxWidth: .infinity)
            .background {
                RoundedRectangle(cornerRadius: 20)
                    .fill(Tokens.palette.card.color.opacity(0.75))
                    .shadow(color: Color.yapText.opacity(0.08), radius: 0, y: 3)
            }
            .overlay(RoundedRectangle(cornerRadius: 20).strokeBorder(Color.yapText.opacity(0.14)))
            .contentShape(RoundedRectangle(cornerRadius: 20))
        }.buttonStyle(.plain)
    }
    private func resumeCard(_ course: Course) -> some View {
        let name = get_language_name(language: course.target_language)
        return Button { select(course) } label: {
            HStack(spacing: 16) {
                icon(course, size: 56)
                VStack(alignment: .leading, spacing: 2) {
                    Text(L("onboarding-resume-course", ["language": name.full])).font(.title3.bold()).foregroundStyle(Color.yapText)
                    Text(L("course-picker-continue-where-you-left-off")).font(.subheadline).foregroundStyle(Color.yapMuted)
                }
                Spacer(minLength: 0)
                Image(systemName: "arrow.right").foregroundStyle(Color.yapText)
            }.padding(20).frame(maxWidth: .infinity).cardSurface()
        }.buttonStyle(.plain)
    }
    private func icon(_ course: Course, size: CGFloat) -> some View {
        Image(get_language_metadata(language: course.target_language).icon).renderingMode(.original).resizable().scaledToFit()
            .frame(width: size, height: size).accessibilityHidden(true)
    }
    private func divider(_ label: String) -> some View {
        HStack(spacing: 12) {
            VStack { Divider() }
            Text(label.uppercased()).font(.caption.weight(.semibold)).tracking(1).foregroundStyle(Color.yapMuted).multilineTextAlignment(.center).fixedSize(horizontal: false, vertical: true).layoutPriority(1)
            VStack { Divider() }
        }
    }
    private func select(_ course: Course) {
        if !onboarded.contains(course.target_language) {
            switch session.deckSelection {
            case let .noLanguageSelected(_, heard), let .languageSelected(_, _, _, heard): session.onboardingHasHeardAbout = heard
            case .loading: session.onboardingHasHeardAbout = false
            }
            session.onboardingCourse = course
            session.prefetchPack(course)
        } else {
            session.addDeckSelectionEvent(.SelectBothLanguages(native: course.native_language, target: course.target_language))
            onSelected()
        }
    }
}
