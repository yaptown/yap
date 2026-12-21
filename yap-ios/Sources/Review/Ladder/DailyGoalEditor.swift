import SwiftUI

struct DailyGoalEditor: View {
    let target: DailyReviewTarget
    let options: [GoalOptionView]
    let addEvent: (DeckEvent) -> Void
    @Environment(\.dynamicTypeSize) private var typeSize
    @State private var pendingTarget: DailyReviewTarget
    init(target: DailyReviewTarget, options: [GoalOptionView], addEvent: @escaping (DeckEvent) -> Void) {
        self.target = target; self.options = options; self.addEvent = addEvent
        _pendingTarget = State(initialValue: target)
    }
    var body: some View {
        VStack(spacing: 12) {
            let columns = Array(repeating: GridItem(.flexible(), spacing: 12), count: typeSize.isAccessibilitySize ? 1 : 2)
            LazyVGrid(columns: columns, spacing: 12) {
                ForEach(options, id: \.target) { goal in
                    let selected = goal.target == pendingTarget
                    Button { pendingTarget = goal.target } label: {
                        VStack(spacing: 2) {
                            Text(goal.label).font(.subheadline.bold())
                            Text(goal.duration_label).font(.caption).foregroundStyle(Color.yapMuted)
                        }
                        .multilineTextAlignment(.center).fixedSize(horizontal: false, vertical: true)
                        .padding(.horizontal, 24).padding(.vertical, 10)
                        .frame(maxWidth: .infinity, maxHeight: .infinity)
                        .foregroundStyle(Color.yapText)
                        .overlay(alignment: .trailing) {
                            if selected {
                                Image(systemName: "checkmark").font(.caption.bold())
                                    .foregroundStyle(Color.yapAccent).padding(.trailing, 8).accessibilityHidden(true)
                            }
                        }
                        .raisedCardSurface(cornerRadius: 12, selected: selected)
                    }.buttonStyle(.plain).accessibilityAddTraits(selected ? .isSelected : [])
                }
            }
            Button(L("daily-goal-editor-set-goal")) {
                if let goal = options.first(where: { $0.target == pendingTarget }) { addEvent(goal.event) }
            }
            .font(.subheadline.weight(.medium)).foregroundStyle(Color.yapOnAccent)
            .padding(.horizontal, 14).frame(minHeight: 36)
            .background(Color.yapAccent, in: RoundedRectangle(cornerRadius: 8))
            // The web dims the whole button rather than graying it out.
            .opacity(pendingTarget == target ? 0.5 : 1)
            .disabled(pendingTarget == target)
        }.frame(maxWidth: .infinity)
    }
}
