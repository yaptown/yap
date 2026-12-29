import SwiftUI

/// A line whose words open their meaning, and from there the line's translation.
struct StoryText: View {
    let line: StoryLineView
    let hugs: Bool
    let translate: () -> Void

    var body: some View {
        let hasRuby = line.grams.contains { !$0.ruby.isEmpty }
        SentenceFlow(spacing: 0, hugs: hugs) {
            ForEach(Array(line.chunks.enumerated()), id: \.offset) { _, chunk in
                HStack(alignment: .lastTextBaseline, spacing: 0) {
                    ForEach(chunk.indices, id: \.self) { index in
                        let gram = line.grams[Int(index)]
                        StoryGramText(gram: gram, reserve: hasRuby, translateLabel: line.translate_label, translate: translate)
                        if Int(index) < line.grams.count - 1 { Text(gram.whitespace) }
                    }
                }
                .padding(.vertical, 2)
            }
        }
        .font(.title3).foregroundStyle(Color.yapText)
    }
}

private struct StoryGramText: View {
    let gram: StoryGram
    let reserve: Bool
    let translateLabel: String
    let translate: () -> Void
    @State private var showing = false

    var body: some View {
        let text = RubyText(text: gram.text, segments: gram.ruby, rubyFont: .caption2.weight(.medium), reserve: reserve)
            .italic(gram.aside).foregroundStyle(gram.aside ? Color.yapMuted : Color.yapText)
        if gram.text.contains(where: \.isLetter) {
            Button { showing = true } label: {
                text.underline(gram.new, pattern: .dot, color: Color.yapMuted)
                    .background(Color.yapText.opacity(showing ? 0.15 : 0), in: RoundedRectangle(cornerRadius: 4))
                    .contentShape(Rectangle())
            }
            .buttonStyle(.plain)
            .accessibilityLabel(gram.text)
            .popover(isPresented: $showing) {
                VStack(alignment: .leading, spacing: 4) {
                    Text(gram.definition?.word ?? gram.text).bold()
                    if let definition = gram.definition { Text(definition.meaning) }
                    Button(translateLabel) { showing = false; translate() }
                        .buttonStyle(.plain).foregroundStyle(Color.yapMuted).padding(.top, 4)
                }
                .font(.body).frame(maxWidth: 280, alignment: .leading)
                .fixedSize(horizontal: false, vertical: true)
                .padding().presentationCompactAdaptation(.popover)
            }
        } else {
            text.accessibilityLabel(gram.text)
        }
    }
}
