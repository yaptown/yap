import SwiftUI

struct StoryText: View {
    let line: StoryLineView

    var body: some View {
        let hasRuby = line.grams.contains { !$0.ruby.isEmpty }
        SentenceFlow(spacing: 0) {
            ForEach(Array(line.chunks.enumerated()), id: \.offset) { _, chunk in
                HStack(alignment: .lastTextBaseline, spacing: 0) {
                    ForEach(chunk.indices, id: \.self) { index in
                        let gram = line.grams[Int(index)]
                        StoryGramText(gram: gram, reserve: hasRuby)
                        Text(gram.whitespace)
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
    @State private var showing = false

    var body: some View {
        let text = RubyText(text: gram.text, segments: gram.ruby, rubyFont: .caption2.weight(.medium), reserve: reserve)
        if let definition = gram.definition {
            Button { showing = true } label: {
                text.underline(pattern: .dot, color: Color.yapMuted)
                    .contentShape(Rectangle())
            }
            .buttonStyle(.plain)
            .accessibilityLabel(gram.text)
            .popover(isPresented: $showing) {
                VStack(alignment: .leading, spacing: 4) {
                    Text(definition.word).bold()
                    Text(definition.meaning)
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
