import SwiftUI

/// The app is already installed, so Start learning goes straight to the courses below.
struct WelcomeView: View {
    let start: () -> Void
    @Environment(\.dynamicTypeSize) private var typeSize

    var body: some View {
        VStack(spacing: 16) {
            VStack(spacing: 0) {
                Text(L("landing-hero.before"))
                Text(L("landing-hero.after")).foregroundStyle(Color.yapHighlight)
            }
            .font(.system(.largeTitle, design: .rounded, weight: .black))
            .accessibilityElement(children: .combine).accessibilityAddTraits(.isHeader)
            Text(L("landing-hero.description")).foregroundStyle(Color.yapMuted)
            // A still from the web globe's reduced-motion renderer, with the same landmarks.
            Image("Globe").resizable().scaledToFit()
                .overlay {
                    GeometryReader { frame in
                        let size = frame.size.width
                        Group {
                            greeting("Bonjour !", .yellow, -8).position(x: size * 0.2, y: size * 0.17)
                            greeting("こんにちは", .white, 7).position(x: size * 0.80, y: size * 0.16)
                            greeting("¡Hola!", Color(red: 1, green: 0.76, blue: 0.92), 6)
                                .position(x: size * 0.18, y: size * 0.82)
                        }.font(.system(size: size * 0.046, weight: .bold, design: .rounded))
                    }
                }
                .frame(maxWidth: typeSize.isAccessibilitySize ? 180 : 310)
                .accessibilityHidden(true)
            Button(action: start) {
                HStack {
                    Text(L("idle-start-learning")).bold()
                    Image(systemName: "arrow.down").accessibilityHidden(true)
                }.padding(.horizontal, 12)
            }
            .buttonStyle(.borderedProminent).controlSize(.large).foregroundStyle(Color.yapOnAccent)
            NavigationLink(L("about-how-it-works")) { AboutView(initialSection: .method) }
                .font(.subheadline.bold())
        }
        .multilineTextAlignment(.center)
        .padding(.vertical, 24)
        .frame(maxWidth: 440)
    }

    private func greeting(_ text: String, _ color: Color, _ angle: Double) -> some View {
        Text(verbatim: text).foregroundStyle(.black).padding(.horizontal, 10).padding(.vertical, 5)
            .background(color, in: Capsule())
            .overlay(Capsule().stroke(.black, lineWidth: 1.5))
            .rotationEffect(.degrees(angle))
    }
}
