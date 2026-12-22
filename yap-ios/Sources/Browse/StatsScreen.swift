import SwiftUI

struct StatsScreen: View {
    let review: ReviewModel
    let open: (CourseRoute) -> Void
    var view: StatsScreenView? = nil
    var body: some View {
        TimelineView(.every(10)) { _ in
            let now = ReviewModel.now
            let view = self.view ?? review.deck.stats_screen_view(banned: review.banned, timestamp_ms: now)
            ScrollViewReader { proxy in
                ScrollView {
                    VStack(alignment: .leading, spacing: 24) {
                        StatsSummary(streak: view.streak, vocabulary: view.vocabulary).id("stats")
                        ActivityCalendar(view: view.activity).id("activity")
                        VStack(spacing: 16) {
                            ListLink(title: view.due.title, label: view.due.label) { open(.due) }.id("due")
                            ListLink(title: view.your_cards.title, label: view.your_cards.label) { open(.yourCards) }
                            ListLink(title: view.assumed_known.title, label: view.assumed_known.label) { open(.assumedKnown) }
                        }.id("words")
                        if let difficult = view.difficult {
                            VStack(alignment: .leading, spacing: 12) {
                                Text(difficult.title).font(.title3.bold()).foregroundStyle(Color.yapText)
                                Text(difficult.note).font(.subheadline).foregroundStyle(Color.yapMuted)
                                CardSummaryList(cards: difficult.cards, timestampMs: now)
                            }.id("difficult")
                        }
                        AllTime(view: view.all_time).id("allTime")
                    }.padding(20).frame(maxWidth: .readableColumn).frame(maxWidth: .infinity)
                }.background(.clear).navigationTitle(view.title)
                #if DEBUG
                .onAppear { DebugHarness.shared.activeScreen = .stats }
                .onChange(of: DebugHarness.shared.commandID) { _, _ in
                    guard DebugHarness.shared.activeScreen == .stats else { return }
                    let command = DebugHarness.shared.command
                    if command.hasPrefix("dump-fixture ") { DebugHarness.dumpFixture(.Stats(view), name: String(command.dropFirst(13))) }
                    if command.hasPrefix("stats-") { proxy.scrollTo(String(command.dropFirst(6)), anchor: .top) }
                    if command == "status" { DebugHarness.log("stats " + view.all_time.totals.map { "\($0.caption)=\($0.value)" }.joined(separator: " ")) }
                }
                #endif
            }
        }
    }
}

/// The two numbers to be proud of sit straight on the background, larger than
/// anything in the cards below.
private struct StatsSummary: View {
    let streak: StreakCardView
    let vocabulary: VocabularyView
    var body: some View {
        VStack(alignment: .leading, spacing: 16) {
            HStack(alignment: .top, spacing: 16) {
                figure(title: streak.title, caption: streak.today_label) {
                    HStack(spacing: 8) {
                        Image(systemName: streak.days > 0 ? "flame.fill" : "flame").font(.title)
                            .foregroundStyle(streak.days > 0 ? Color.yapCaution : Color.yapMuted)
                            .accessibilityHidden(true)
                        Text(streak.days_label)
                    }
                }
                VStack(alignment: .leading, spacing: 8) {
                    figure(title: vocabulary.title, caption: vocabulary.caption) { Text(vocabulary.percent_label) }
                    ThinProgressBar(percent: vocabulary.percent).accessibilityLabel(vocabulary.title)
                }
            }
            Text(vocabulary.explanation).font(.subheadline).foregroundStyle(Color.yapMuted)
        }
    }
    private func figure(title: String, caption: String, @ViewBuilder value: () -> some View) -> some View {
        VStack(alignment: .leading, spacing: 4) {
            Text(title).font(.subheadline).foregroundStyle(Color.yapMuted)
            value().font(.system(size: 36, weight: .bold)).foregroundStyle(Color.yapText)
                .lineLimit(1).minimumScaleFactor(0.6)
            Text(caption).font(.subheadline).foregroundStyle(Color.yapMuted)
        }.frame(maxWidth: .infinity, alignment: .leading)
    }
}

private struct ListLink: View {
    let title: String
    let label: String
    let action: () -> Void
    var body: some View {
        Button(action: action) {
            HStack(spacing: 12) {
                VStack(alignment: .leading, spacing: 4) {
                    Text(title).font(.headline).foregroundStyle(Color.yapText)
                    Text(label).font(.subheadline).foregroundStyle(Color.yapMuted)
                }
                Spacer(minLength: 0)
                Image(systemName: "chevron.right").font(.footnote).foregroundStyle(Color.yapMuted)
            }.padding(16).raisedCardSurface()
        }.buttonStyle(.plain)
    }
}

private struct AllTime: View {
    let view: AllTimeView
    var body: some View {
        VStack(alignment: .leading, spacing: 16) {
            Text(view.title).font(.subheadline.weight(.semibold)).foregroundStyle(Color.yapMuted)
            HStack(spacing: 16) {
                ForEach(view.totals, id: \.caption) { total in
                    VStack(alignment: .leading, spacing: 2) {
                        Text(total.value).font(.headline.monospacedDigit()).foregroundStyle(Color.yapText)
                        Text(total.caption).font(.subheadline).foregroundStyle(Color.yapMuted)
                    }.frame(maxWidth: .infinity, alignment: .leading)
                }
            }
            if let reviews = view.reviews { ReviewTotalChart(view: reviews) }
        }.padding(16).quietSurface()
    }
}
