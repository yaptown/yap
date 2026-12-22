import SwiftUI
import CoreText

extension DynamicColor {
    var color: Color {
        Color(uiColor: UIColor { traits in
            let rgba = traits.userInterfaceStyle == .dark ? dark : light
            return UIColor(red: rgba.r, green: rgba.g, blue: rgba.b, alpha: rgba.a)
        })
    }
}

@MainActor enum Tokens {
    static let palette = design_palette()
}

extension Color {
    // The web's accent is its primary token: deep plum in light, near-white pink in dark.
    @MainActor static let yapAccent = Tokens.palette.primary.color
    @MainActor static let yapOnAccent = Tokens.palette.primary_foreground.color
    /// Saturated enough to read as "on" for switches, which near-white would not be in dark mode.
    @MainActor static let yapSwitchTint = Tokens.palette.accent_foreground.color
    @MainActor static let yapHighlight = Tokens.palette.accent_foreground.color
    @MainActor static let yapText = Tokens.palette.foreground.color
    @MainActor static let yapMuted = Tokens.palette.muted_foreground.color
    @MainActor static let yapMutedSurface = Tokens.palette.muted.color
    @MainActor static let yapInput = Tokens.palette.input.color
    @MainActor static let yapBorder = Tokens.palette.border.color
    @MainActor static let yapBackground = Tokens.palette.background.color
    @MainActor static let yapDestructiveForeground = Tokens.palette.destructive_foreground.color
    @MainActor static let yapPositiveForeground = Tokens.palette.positive_foreground.color
    @MainActor static let yapPositive = Tokens.palette.positive.color
    @MainActor static let yapPositiveSurface = Tokens.palette.positive_surface.color
    @MainActor static let yapPositiveBorder = Tokens.palette.positive_border.color
    @MainActor static let yapPositiveField = Tokens.palette.positive_field.color
    @MainActor static let yapCautionForeground = Tokens.palette.caution_foreground.color
    @MainActor static let yapCaution = Tokens.palette.caution.color
    @MainActor static let yapCautionSurface = Tokens.palette.caution_surface.color
    @MainActor static let yapCautionBorder = Tokens.palette.caution_border.color
    @MainActor static let yapCautionField = Tokens.palette.caution_field.color
    @MainActor static let yapWarningForeground = Tokens.palette.warning_foreground.color
    @MainActor static let yapWarning = Tokens.palette.warning.color
    @MainActor static let yapWarningSurface = Tokens.palette.warning_surface.color
    @MainActor static let yapWarningBorder = Tokens.palette.warning_border.color
    @MainActor static let yapWarningField = Tokens.palette.warning_field.color
    @MainActor static let yapNegativeForeground = Tokens.palette.negative_foreground.color
    @MainActor static let yapNegative = Tokens.palette.negative.color
    @MainActor static let yapNegativeSurface = Tokens.palette.negative_surface.color
    @MainActor static let yapNegativeBorder = Tokens.palette.negative_border.color
    @MainActor static let yapNegativeField = Tokens.palette.negative_field.color
    @MainActor static let yapInfoForeground = Tokens.palette.info_foreground.color
    @MainActor static let yapInfo = Tokens.palette.info.color
    @MainActor static let yapInfoSurface = Tokens.palette.info_surface.color
    @MainActor static let yapInfoBorder = Tokens.palette.info_border.color
    @MainActor static let yapInfoField = Tokens.palette.info_field.color
}

/// The default card surface for study and browse screens:
/// Liquid Glass on iOS 26, a translucent material before it.
private struct CardSurface: ViewModifier {
    @Environment(\.accessibilityReduceTransparency) private var reduceTransparency
    @Environment(\.cardGlass) private var glass
    func body(content: Content) -> some View {
        // Only the surface switches, so the card's contents keep their identity.
        content.background { surface }
    }
    @ViewBuilder private var surface: some View {
        let shape = RoundedRectangle(cornerRadius: 20, style: .continuous)
        if #available(iOS 26, *), glass {
            Color.clear.glassEffect(.regular.tint(Tokens.palette.card.color.opacity(0.12)), in: shape)
        } else {
            shape.fill(Tokens.palette.card.color.opacity(0.18))
                .background { shape.fill(.ultraThinMaterial).opacity(reduceTransparency ? 1 : 0.65) }
                .overlay { shape.strokeBorder(Color(uiColor: .separator).opacity(0.5)) }
        }
    }
}

extension EnvironmentValues {
    /// Glass doesn't follow a rotated view, so a card being swiped turns it off.
    @Entry var cardGlass = true
}

extension CGFloat {
    /// The web's `max-w-2xl` column: on iPad every screen keeps a phone-like
    /// measure centered on the background rather than stretching edge to edge.
    static let readableColumn: CGFloat = 600
}

/// A list can't take a frame cap without clipping its scroll area to the column,
/// so it insets its content instead and still scrolls from anywhere on screen.
private struct ReadableListMargins: ViewModifier {
    @State private var width: CGFloat = 0
    func body(content: Content) -> some View {
        // Nil keeps the list's own inset where the screen is no wider than the column.
        content.contentMargins(.horizontal, width > .readableColumn ? (width - .readableColumn) / 2 : nil, for: .scrollContent)
            .onGeometryChange(for: CGFloat.self, of: \.size.width) { width = $0 }
    }
}

extension View {
    func readableListMargins() -> some View { modifier(ReadableListMargins()) }

    @ViewBuilder func cardSurface(raised: Bool = false) -> some View {
        if raised { raisedCardSurface() } else { modifier(CardSurface()) }
    }

    /// Shared by tappable choices and the review prompt they open.
    func raisedCardSurface(cornerRadius: CGFloat = 16, selected: Bool = false) -> some View {
        let shape = RoundedRectangle(cornerRadius: cornerRadius, style: .continuous)
        return background(Tokens.palette.card.color.opacity(0.75))
            .clipShape(shape)
            .overlay {
                shape.strokeBorder(selected ? Color.yapAccent : Color.yapText.opacity(0.15),
                                   lineWidth: selected ? 2 : 1)
            }
            .background { shape.offset(y: 3).subtracting(shape).fill(Color.yapBorder) }
            .contentShape(shape)
    }

    /// A lighter surface than a card, for secondary panels that shouldn't compete
    /// with the card beside them (the web's `light` card variant).
    func quietSurface(cornerRadius: CGFloat = 20) -> some View {
        let shape = RoundedRectangle(cornerRadius: cornerRadius, style: .continuous)
        return background { shape.fill(.ultraThinMaterial).opacity(0.5) }
            .overlay { shape.strokeBorder(Color(uiColor: .separator).opacity(0.5)) }
    }

    /// A box inside a card (a sense, a word tile): a translucent wash with a
    /// hairline, so the glass behind it still shows through.
    func insetSurface(cornerRadius: CGFloat = 12, fill: Color = Color(uiColor: .systemBackground).opacity(0.35)) -> some View {
        let shape = RoundedRectangle(cornerRadius: cornerRadius, style: .continuous)
        return background(fill, in: shape)
            .overlay { shape.strokeBorder(Color(uiColor: .separator).opacity(0.4)) }
    }

    /// Pins controls below a scroll view without a hard-edged backdrop, so the
    /// animated background runs unbroken to the bottom of the screen. On iOS 26
    /// the system's soft scroll-edge effect fades content scrolling beneath them.
    /// It's asked for explicitly: iOS 27's automatic style draws a hard-edged
    /// frosted slab behind the whole bar instead.
    @ViewBuilder func bottomBar<Bar: View>(@ViewBuilder _ bar: () -> Bar) -> some View {
        if #available(iOS 26, *) { scrollEdgeEffectStyle(.soft, for: .bottom).safeAreaBar(edge: .bottom, spacing: 0, content: bar) }
        else { safeAreaInset(edge: .bottom, spacing: 0, content: bar) }
    }
}

struct StudyCard<Content: View>: View {
    var alignment: HorizontalAlignment = .leading
    var spacing: CGFloat = 12
    /// The web's `<Card animate>`: study-step cards fade and grow in as they appear.
    var animated = false
    var raised = false
    var inset: CGFloat = 16
    @ViewBuilder var content: Content
    var body: some View {
        VStack(alignment: alignment, spacing: spacing) { content }
            .frame(maxWidth: .infinity, alignment: Alignment(horizontal: alignment, vertical: .center)).padding(inset)
            .cardSurface(raised: raised)
            .modifier(Entrance(scale: animated ? 0.95 : 1, rise: 0, duration: animated ? 0.3 : 0))
    }
}

/// The web's labelled progress bar: thick, with the label printed inside and
/// inverted over the fill, plus an optional lighter segment for a projection.
struct LabeledProgressBar: View, Equatable {
    let percent: Double
    let label: String
    var projected: Double? = nil
    var body: some View {
        let known = min(max(percent / 100, 0), 1)
        let after = min(max((projected ?? 0) / 100, known), 1)
        let text = Text(label).font(.subheadline.monospaced().weight(.semibold))
        GeometryReader { geometry in
            let width = geometry.size.width
            ZStack(alignment: .leading) {
                Color.yapAccent.opacity(0.1)
                Color.yapAccent.opacity(0.3).frame(width: width * after)
                Color.yapAccent.frame(width: width * known)
                text.foregroundStyle(Color.yapAccent).frame(maxWidth: .infinity)
                text.foregroundStyle(Color.yapOnAccent).frame(maxWidth: .infinity)
                    .mask(alignment: .leading) { Rectangle().frame(width: width * known) }
            }
        }
        .frame(height: 24).clipShape(Capsule())
        .accessibilityElement().accessibilityValue(label)
    }
}

/// The web's default `Progress`: a hairline track for progress that has its label beside it.
struct ThinProgressBar: View {
    let percent: Double
    var body: some View {
        let fraction = min(max(percent / 100, 0), 1)
        Capsule().fill(Color.yapAccent.opacity(0.1))
            .overlay(alignment: .leading) {
                GeometryReader { Color.yapAccent.frame(width: $0.size.width * fraction) }
            }
            .frame(height: 8).clipShape(Capsule())
            .accessibilityElement().accessibilityValue(Text(fraction, format: .percent.precision(.fractionLength(0))))
    }
}

/// A titled group of rows on the shared card surface.
struct CardSection<Content: View>: View {
    var title: String?
    @ViewBuilder var content: Content
    init(_ title: String? = nil, @ViewBuilder content: () -> Content) {
        self.title = title; self.content = content()
    }
    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            if let title {
                Text(title.uppercased()).font(.caption.weight(.semibold)).tracking(1).foregroundStyle(Color.yapMuted)
                    .padding(.horizontal, 16)
            }
            VStack(alignment: .leading, spacing: 0) { content }
                .padding(.horizontal, 16).padding(.vertical, 4)
                .frame(maxWidth: .infinity, alignment: .leading).cardSurface()
        }
    }
}

extension View {
    /// The web's `fade-in` family: fade in while rising 10pt.
    func fadeIn(duration: Double = 0.6, delay: Double = 0) -> some View {
        modifier(Entrance(scale: 1, rise: 10, duration: duration, delay: delay))
    }
}

/// Plays once when the view appears; Reduce Motion keeps only the fade.
private struct Entrance: ViewModifier {
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    let scale: CGFloat
    let rise: CGFloat
    let duration: Double
    var delay: Double = 0
    @State private var shown = false
    func body(content: Content) -> some View {
        let settled = shown || duration == 0
        content
            .opacity(settled ? 1 : 0)
            .scaleEffect(settled || reduceMotion ? 1 : scale)
            .offset(y: settled || reduceMotion ? 0 : rise)
            .onAppear {
                guard duration > 0 else { return }
                withAnimation(.easeOut(duration: duration).delay(delay)) { shown = true }
            }
    }
}

@MainActor enum Theme {
    // UIFont can return a descriptor even when the simulator's on-demand emoji
    // asset is missing. Avoid displaying replacement glyphs in that case.
    static let emojiFontAvailable: Bool = {
        let font = CTFontCreateWithName("AppleColorEmoji" as CFString, 28, nil)
        guard let url = CTFontCopyAttribute(font, kCTFontURLAttribute) as? URL else { return false }
        return FileManager.default.fileExists(atPath: url.path)
    }()
}

struct ReviewBadge: View {
    let text: String
    var body: some View {
        Text(text).font(.caption.weight(.semibold))
            .foregroundStyle(Color.yapAccent).padding(.horizontal, 8).padding(.vertical, 4)
            .background(Color.yapAccent.opacity(0.12), in: Capsule())
    }
}

extension ToolbarItem {
    /// Plain content in the bar (a wordmark, not a control) without iOS 26's glass capsule.
    @ToolbarContentBuilder func hidingSharedBackground() -> some ToolbarContent {
        if #available(iOS 26, *) { sharedBackgroundVisibility(.hidden) } else { self }
    }
}

extension TimelineSchedule where Self == PeriodicTimelineSchedule {
    /// A periodic schedule anchored to launch. `.periodic(from: .now, …)` is a new
    /// schedule on every body pass, and a changed schedule refreshes its timeline at
    /// once; two of them on screen kept refreshing each other tens of thousands of
    /// times a second, pinning the main thread and heating the phone.
    static func every(_ seconds: TimeInterval) -> PeriodicTimelineSchedule { .periodic(from: timelineAnchor, by: seconds) }
}

private let timelineAnchor = Date()
