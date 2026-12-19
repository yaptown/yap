import SwiftUI

struct AboutView: View {
    enum Section: String, CaseIterable {
        case philosophy = "about-philosophy"
        case method = "about-how-it-works"
        case offline = "about-offline-first-pwa-and-ios-app"
        case author = "about-who-am-i"
        case credits = "common-credits"
    }

    var initialSection: Section? = nil
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @Environment(\.colorScheme) private var scheme

    var body: some View {
        ScrollViewReader { reader in
            ScrollView {
                VStack(spacing: 0) {
                    header
                    VStack(alignment: .leading, spacing: 0) {
                        ForEach(Section.allCases, id: \.self) { section in
                            VStack(alignment: .leading, spacing: 16) {
                                Text(L(section.rawValue))
                                    .font(.system(.title, design: .rounded, weight: .heavy))
                                    .accessibilityAddTraits(.isHeader)
                                content(section)
                            }
                            .lineSpacing(4).padding(.vertical, 28).id(section)
                            if section != .credits { Divider() }
                        }
                    }
                    .padding(.horizontal, 22).frame(maxWidth: .readableColumn)
                }
            }
            .background(Color.yapBackground)
            .navigationTitle(L("common-about")).navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .topBarTrailing) {
                    Menu {
                        ForEach(Section.allCases, id: \.self) { section in
                            Button(L(section.rawValue)) {
                                withAnimation(reduceMotion ? nil : .easeInOut) {
                                    reader.scrollTo(section, anchor: .top)
                                }
                            }
                        }
                    } label: {
                        Label(L("common-about"), systemImage: "list.bullet")
                    }
                }
            }
            .onAppear {
                if let initialSection { reader.scrollTo(initialSection, anchor: .top) }
            }
            #if DEBUG
            .onChange(of: DebugHarness.shared.commandID) { _, _ in
                if DebugHarness.shared.command == "credits" { reader.scrollTo(Section.credits, anchor: .top) }
            }
            #endif
        }
    }

    private var header: some View {
        VStack(spacing: 20) {
            Text(L("about-about-yap-town"))
                .font(.system(.largeTitle, design: .rounded, weight: .black))
                .multilineTextAlignment(.center).foregroundStyle(Color.yapText)
                .padding(.horizontal).accessibilityAddTraits(.isHeader)
            GeometryReader { geometry in
                let width = geometry.size.width
                ZStack(alignment: .bottomLeading) {
                    Circle().fill(scheme == .dark ? Color(red: 1, green: 0.8, blue: 0.58) : Color.yellow)
                        .frame(width: width * 0.5).offset(x: width * 0.15)
                    landmark("deu.neuschwanstein", width * 0.34)
                    landmark("fra.eiffel", width * 0.53).offset(x: width * 0.2)
                    landmark("jpn.torii", width * 0.36).offset(x: width * 0.64, y: width * 0.045)
                    landmark("por-pt.tram", width * 0.26).offset(x: width * 0.47, y: width * 0.02)
                }
                .frame(width: width, height: geometry.size.height, alignment: .bottomLeading)
                .accessibilityHidden(true)
            }
            .aspectRatio(2, contentMode: .fit).frame(maxWidth: 400).padding(.horizontal, 20)
        }
        .padding(.top, 24).frame(maxWidth: .infinity).clipped()
        .background(LinearGradient(colors: scheme == .dark
            ? [Color(red: 0.65, green: 0.6, blue: 0.8), Color(red: 0.92, green: 0.71, blue: 0.74)]
            : [Color(red: 0.72, green: 0.88, blue: 0.85), Color(red: 1, green: 0.81, blue: 0.73)],
            startPoint: .top, endPoint: .bottom))
        .environment(\.colorScheme, .light)
    }

    private func landmark(_ name: String, _ size: CGFloat) -> some View {
        Image(name + "-bare").renderingMode(.original).resizable().scaledToFit()
            .frame(width: size, height: size)
    }

    @ViewBuilder private func content(_ section: Section) -> some View {
        switch section {
        case .philosophy:
            Text(L("about-i-believe-that-efficient-and-effective-language-learning-options"))
                .font(.system(.title3, design: .rounded, weight: .bold))
            Text(L("about-the-most-famous-concepts-in-language-learning-are-spaced"))
        case .method:
            Text(L("about-yap-tries-to-keep-track-of-what-words-you"))
            Text(L("about-furthermore-yap-selects-sentences-that-also-contain-words-that"))
            Text(L("about-this-approach-helps-you-build-vocabulary-and-grammar-intuition"))
        case .offline:
            Text(L("about-yap-town-works-fully-offline-this-means-you-can"))
        case .author:
            Text(.init(L("about-created-by-author", ["author": "[André Popovitch](https://twitter.com/chadnauseam)"])))
            Link(L("about-view-on-github"), destination: URL(string: "https://github.com/yaptown/yap")!)
            Link(L("about-join-the-discord"), destination: URL(string: "https://discord.gg/mpgqfsH")!)
            if let image = Self.photo {
                Image(uiImage: image).resizable().scaledToFit().clipShape(RoundedRectangle(cornerRadius: 16))
                    .accessibilityLabel(L("about-a-man-and-woman-dressed-formally-both-are-smiling"))
                Text(L("about-here-is-a-picture-of-me-and-my-girlfriend"))
                    .font(.subheadline.italic()).foregroundStyle(Color.yapMuted)
            }
        case .credits:
            Text(L("about-yap-s-sentences-come-from-tatoeba-and-film-subtitles"))
            Link(L("about-see-the-full-credits-and-licences"), destination: URL(string: "https://github.com/yaptown/yap/blob/main/CREDITS.md")!)
        }
    }

    private static let photo = Bundle.main.path(forResource: "selfie", ofType: "webp")
        .flatMap(UIImage.init(contentsOfFile:))
}
