import { Fragment } from "react";
import type { Language, StoryLineView } from "../../../yap-frontend-rs/pkg";
import { Ruby, TargetLanguageText } from "@/components/TargetLanguageText";
import { Button } from "@/components/ui/button";
import { Popover, PopoverClose, PopoverContent, PopoverTrigger } from "@/components/ui/popover";
import { cn } from "@/lib/utils";

/** A line whose words open their meaning, and from there the line's translation. */
export function StoryText({ line, language, onTranslate }: { line: StoryLineView; language: Language; onTranslate: () => void }) {
  const word = (index: number) => {
    const { text, ruby, definition, new: isNew, aside } = line.grams[index];
    const shown = <Ruby segments={ruby}>{text}</Ruby>;
    const style = cn(aside && "text-muted-foreground italic");
    if (!/\p{L}/u.test(text)) return <span className={style}>{shown}</span>;
    return (
      <Popover>
        <PopoverTrigger asChild>
          {/* Not a <button>, which is a box: a phrase wraps with the text around it. */}
          <span
            role="button"
            tabIndex={0}
            onKeyDown={(event) => {
              if (event.key !== "Enter" && event.key !== " ") return;
              event.preventDefault();
              event.currentTarget.click();
            }}
            className={cn(
              style,
              "-mx-0.5 cursor-pointer rounded-sm box-decoration-clone px-0.5 hover:bg-foreground/10 focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none data-[state=open]:bg-foreground/15",
              isNew && "underline decoration-current/40 decoration-dotted underline-offset-4",
            )}
          >
            {shown}
          </span>
        </PopoverTrigger>
        <PopoverContent side="top" collisionPadding={12} className="flex w-fit max-w-72 flex-col items-start gap-1 text-base">
          <strong>
            <TargetLanguageText language={language}>{definition?.word ?? text}</TargetLanguageText>
          </strong>
          {definition && <span>{definition.meaning}</span>}
          <PopoverClose asChild>
            <Button variant="link" className="h-auto p-0 pt-1 text-muted-foreground" onClick={onTranslate}>
              {line.translate_label}
            </Button>
          </PopoverClose>
        </PopoverContent>
      </Popover>
    );
  };
  return (
    // Scripts without spaces break between words, not inside one that fits.
    <span className="text-xl leading-relaxed break-keep wrap-anywhere">
      <TargetLanguageText language={language}>
        {line.chunks.map((chunk, at) => (
          <Fragment key={at}>
            {chunk.indices.map((index, offset) => (
              <Fragment key={index}>
                {word(index)}
                {/* A space inside a chunk, as in `Non !`, is no place to break. */}
                {offset + 1 < chunk.indices.length && line.grams[index].whitespace && "\u00a0"}
              </Fragment>
            ))}
            {chunk.trailing_whitespace}
            <wbr />
          </Fragment>
        ))}
      </TargetLanguageText>
    </span>
  );
}
