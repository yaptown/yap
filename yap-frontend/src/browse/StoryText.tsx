import type { StoryLineView } from "../../../yap-frontend-rs/pkg";
import { SentenceChunks } from "@/components/SentenceChunks";
import { Ruby, TargetLanguageText } from "@/components/TargetLanguageText";
import { Popover, PopoverContent, PopoverTrigger } from "@/components/ui/popover";

export function StoryText({ line }: { line: StoryLineView }) {
  return (
    <span className="text-xl leading-relaxed">
      <TargetLanguageText language={line.language}>
        <SentenceChunks chunks={line.chunks}>
          {(index, last) => {
            const gram = line.grams[index];
            const { definition } = gram;
            const text = <Ruby segments={gram.ruby}>{gram.text}</Ruby>;
            return (
              <>
                {definition ? (
                  <Popover>
                    <PopoverTrigger
                      aria-label={gram.text}
                      className="cursor-pointer rounded-sm underline decoration-current/35 decoration-dotted underline-offset-4 hover:bg-foreground/5 focus-visible:ring-2 focus-visible:ring-ring data-[state=open]:bg-foreground/10"
                    >
                      {text}
                    </PopoverTrigger>
                    <PopoverContent side="top" collisionPadding={12} className="grid w-fit max-w-72 gap-1 text-base">
                      <strong><TargetLanguageText language={line.language}>{definition.word}</TargetLanguageText></strong>
                      <span>{definition.meaning}</span>
                    </PopoverContent>
                  </Popover>
                ) : text}
                {!last && gram.whitespace}
              </>
            );
          }}
        </SentenceChunks>
      </TargetLanguageText>
    </span>
  );
}
