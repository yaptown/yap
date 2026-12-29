import { useEffect, useState, type ReactNode } from "react";
import type {
  Deck,
  Language,
  StoryCharacter,
  StoryEvent,
  StoryLineView,
  StoryPromptView,
  StoryTurnView,
  StoryUpcomingView,
} from "../../../yap-frontend-rs/pkg";
import { AudioButton } from "@/audio/AudioButton";
import { Drawing } from "@/components/Drawing";
import { TargetLanguageText } from "@/components/TargetLanguageText";
import { useWeapon } from "@/core/weapon";
import { cn } from "@/lib/utils";
import { StoryText } from "./StoryText";

// Round, where the app's other corners are squircles: a small squircle reads as a box.
const bubble = "rounded-[22px] [corner-shape:round]! px-4 py-2.5";

/** A character's face, or their initial for a crowd or while it loads. */
function Face({ deck, speaker }: { deck: Deck; speaker: StoryCharacter }) {
  const weapon = useWeapon();
  const [svg, setSvg] = useState<string>();
  const { name, portrait } = speaker;
  const key = portrait && JSON.stringify(portrait);
  useEffect(() => {
    if (!key) return;
    let cancelled = false;
    const course = {
      targetLanguage: deck.get_target_language(),
      nativeLanguage: deck.get_native_language(),
    };
    weapon.story_portrait(course, JSON.parse(key)).then(
      (svg) => !cancelled && setSvg(svg),
      () => {}, // Offline and never downloaded: the initial stays.
    );
    return () => {
      cancelled = true;
    };
  }, [weapon, deck, key]);
  return (
    <div
      aria-hidden
      className="grid size-10 place-items-center overflow-hidden rounded-full bg-secondary font-semibold text-muted-foreground"
    >
      {svg ? <Drawing svg={svg} alt="" className="size-full" /> : [...name][0]}
    </div>
  );
}

/** Someone else's side of the thread: their face, and their name over the first bubble. */
function Theirs({ deck, speaker, children }: { deck: Deck; speaker?: StoryCharacter; children: ReactNode }) {
  return (
    <>
      <div className="w-10 shrink-0 self-start">{speaker && <Face deck={deck} speaker={speaker} />}</div>
      <div className="flex min-w-0 flex-col items-start gap-1">
        {speaker && <span className="px-1 text-sm font-semibold text-muted-foreground">{speaker.name}</span>}
        <div className={cn(bubble, "bg-primary/7", speaker && "rounded-tl-[6px]")}>{children}</div>
      </div>
    </>
  );
}

function Message({ line, language, deck, accessToken, onTranslate }: {
  line: StoryLineView;
  language: Language;
  deck: Deck;
  accessToken: string | undefined;
  onTranslate: () => void;
}) {
  const text = (
    <>
      <StoryText line={line} language={language} onTranslate={onTranslate} />
      {line.translation && <p className="mt-1 text-base text-muted-foreground">{line.translation}</p>}
    </>
  );
  return (
    <div
      className={cn(
        "flex items-end gap-1.5 motion-safe:animate-[message-in_260ms_cubic-bezier(0.2,0.9,0.3,1.2)_both]",
        line.side === "Yours" ? "origin-bottom-right flex-row-reverse pl-12" : "origin-bottom-left",
        // Bubbles in a row from one person sit together.
        (line.side !== "Theirs" || line.speaker) && "pt-3",
      )}
    >
      {line.side === "Theirs" && <Theirs deck={deck} speaker={line.speaker}>{text}</Theirs>}
      {line.side === "Yours" && <div className={cn(bubble, "min-w-0 rounded-br-[6px] bg-primary/20")}>{text}</div>}
      {line.side === "Narration" && <div className="min-w-0 flex-1 px-1">{text}</div>}
      <AudioButton
        audioRequest={line.audio}
        accessToken={accessToken}
        className="relative size-8 shrink-0 text-muted-foreground after:absolute after:-inset-1.5 [&_svg]:size-4.5"
      />
    </div>
  );
}

/** Someone is typing. */
function Typing({ upcoming, deck }: { upcoming: StoryUpcomingView; deck: Deck }) {
  if (!upcoming.typing) return null;
  const { speaker } = upcoming.typing;
  return (
    <div aria-hidden className={cn("flex items-end gap-1.5 motion-safe:animate-[message-in_200ms_ease-out_both]", speaker && "pt-3")}>
      <Theirs deck={deck} speaker={speaker}>
        <span className="flex h-7 items-center gap-1">
          {[0, 1, 2].map((dot) => (
            <span
              key={dot}
              className="size-2 rounded-full bg-muted-foreground/60 motion-safe:animate-[typing-dot_1s_ease-in-out_infinite]"
              style={{ animationDelay: `${dot * 140}ms` }}
            />
          ))}
        </span>
      </Theirs>
    </div>
  );
}

/** A scene, under the words that led to it. */
export function StoryTurn({ said, turn, upcoming, language, deck, accessToken, onTranslate }: {
  said: string | undefined;
  turn: StoryTurnView;
  upcoming?: StoryUpcomingView;
  language: Language;
  deck: Deck;
  accessToken: string | undefined;
  onTranslate: (line: number) => void;
}) {
  return (
    <>
      {said !== undefined && (
        <p className={cn(bubble, "mt-3 ml-12 self-end rounded-br-[6px] bg-primary text-xl text-primary-foreground")}>
          <TargetLanguageText language={language}>{said}</TargetLanguageText>
        </p>
      )}
      {turn.lines.map((line, index) => (
        <Message
          key={index}
          line={line}
          language={language}
          deck={deck}
          accessToken={accessToken}
          onTranslate={() => onTranslate(index)}
        />
      ))}
      {upcoming && <Typing upcoming={upcoming} deck={deck} />}
    </>
  );
}

/** What the player could say, as the bubbles it would become. */
export function StoryChoices({ prompt, language, send }: { prompt: StoryPromptView; language: Language; send: (event: StoryEvent) => void }) {
  return (
    <section className="flex flex-col items-end gap-2 pt-6 pl-12 motion-safe:animate-[message-in_260ms_ease-out_both]">
      <h2 className="px-1 text-sm font-semibold text-muted-foreground">{prompt.title}</h2>
      {prompt.choices.map((choice, index) => {
        const Choice = prompt.choices_tappable ? "button" : "div";
        return (
          <Choice
            key={index}
            onClick={prompt.choices_tappable ? () => send({ type: "ChoiceTapped", choice: index }) : undefined}
            className={cn(
              bubble,
              "flex flex-col rounded-br-[6px] border-2 border-dashed border-primary/30 text-left",
              prompt.choices_tappable && "cursor-pointer border-solid hover:bg-primary/10 focus-visible:ring-2 focus-visible:ring-ring",
            )}
          >
            <span>{choice.text}</span>
            {choice.answer !== undefined && (
              <span className="text-lg font-semibold">
                <TargetLanguageText language={language}>{choice.answer}</TargetLanguageText>
              </span>
            )}
          </Choice>
        );
      })}
      {prompt.show_answers_label && (
        <button
          type="button"
          className="cursor-pointer rounded-sm px-1 py-1 text-sm font-medium text-muted-foreground underline underline-offset-4 hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring"
          onClick={() => send({ type: "ShowAnswers" })}
        >
          {prompt.show_answers_label}
        </button>
      )}
    </section>
  );
}
