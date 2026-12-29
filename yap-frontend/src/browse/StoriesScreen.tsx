import { useEffect, useMemo, useRef, useState, useSyncExternalStore } from "react";
import { Link, Navigate, useNavigate, useParams } from "react-router-dom";
import { ArrowUp, LoaderCircle } from "lucide-react";
import {
  get_audio,
  match_story_choice,
  type Deck,
  type FinishedStory,
  type Language,
  type StoryCardView,
  type StoryEndingView,
  type StoryEvent,
  type StoryPromptView,
  type StoryPlayer,
} from "../../../yap-frontend-rs/pkg";
import type { UserInfo } from "@/app/context";
import { DeckPage } from "@/app/DeckPage";
import { AccentedCharacterKeyboard } from "@/components/AccentedCharacterKeyboard";
import { Drawing } from "@/components/Drawing";
import { StoryChoices, StoryTurn, type Speaking } from "./StoryThread";
import { TargetLanguageText } from "@/components/TargetLanguageText";
import { TopPageLayout } from "@/components/TopPageLayout";
import { Button } from "@/components/ui/button";
import { Card } from "@/components/ui/card";
import { useWeapon } from "@/core/weapon";

/** The story's cover. Its space is held until the course's drawings are here. */
function StoryCover({ deck, id }: { deck: Deck; id: string }) {
  const weapon = useWeapon();
  const [svg, setSvg] = useState<string>();
  const targetLanguage = deck.get_target_language();
  const nativeLanguage = deck.get_native_language();
  useEffect(() => {
    let cancelled = false;
    weapon.story_cover({ targetLanguage, nativeLanguage }, id).then(
      (svg) => !cancelled && setSvg(svg),
      () => {}, // Offline and never downloaded: the space stays, tinted.
    );
    return () => {
      cancelled = true;
    };
  }, [weapon, targetLanguage, nativeLanguage, id]);
  return svg === undefined ? (
    <div className="aspect-[8/5] w-full bg-foreground/5" />
  ) : (
    <Drawing svg={svg} alt="" className="aspect-[8/5] w-full object-cover" />
  );
}

function StoryCard({ story, deck, language }: { story: StoryCardView; deck: Deck; language: Language }) {
  return (
    <Link
      to={`/stories/${encodeURIComponent(story.id)}`}
      className="flex rounded-xl focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
    >
      <Card variant="raised" className="w-full gap-0 overflow-hidden py-0">
        <StoryCover deck={deck} id={story.id} />
        <div className="flex flex-1 flex-col gap-3 p-4">
          <div className="flex flex-1 flex-col gap-1">
            <h2 className="text-lg font-semibold leading-tight">
              <TargetLanguageText language={language}>{story.title}</TargetLanguageText>
            </h2>
            <p className="text-sm text-muted-foreground">{story.title_translation}</p>
          </div>
          <p className="text-xs text-muted-foreground tabular-nums">{story.endings_label ?? story.known_label}</p>
        </div>
      </Card>
    </Link>
  );
}

function StoryList({ deck, userInfo }: { deck: Deck; userInfo: UserInfo | undefined }) {
  const weapon = useWeapon();
  const navigate = useNavigate();
  const language = deck.get_target_language();
  // The list waits for this, so a finished story doesn't jump to the end once it's known.
  const [finished, setFinished] = useState<FinishedStory[]>();
  useEffect(() => {
    let cancelled = false;
    void weapon.finished_stories(language).then((finished) => !cancelled && setFinished(finished));
    return () => {
      cancelled = true;
    };
  }, [weapon, language]);
  const view = useMemo(() => finished && deck.stories_screen_view(finished), [deck, finished]);
  if (!view) return null;
  return (
    <TopPageLayout
      userInfo={userInfo}
      headerProps={{ backButton: { label: view.home, onBack: () => navigate("/home") } }}
    >
      <main className="mx-auto flex w-full max-w-4xl flex-col gap-4 p-5" data-page="stories">
        <h1 className="text-3xl font-bold">{view.title}</h1>
        <div className="grid grid-cols-2 gap-4 md:grid-cols-3">
          {view.stories.map((story) => (
            <StoryCard key={story.id} story={story} deck={deck} language={language} />
          ))}
        </div>
      </main>
    </TopPageLayout>
  );
}

/** Where the player types, kept at the bottom of the thread like a messenger's. */
function StoryComposer({
  prompt,
  language,
  send,
}: {
  prompt: StoryPromptView;
  language: Language;
  send: (event: StoryEvent) => void;
}) {
  const input = useRef<HTMLInputElement>(null);
  const insert = (character: string) => {
    const field = input.current!;
    field.setRangeText(character, field.selectionStart!, field.selectionEnd!, "end");
    send({ type: "DraftChanged", text: field.value });
  };
  return (
    <>
      {prompt.status && (
        <p role="status" className="px-1 text-sm text-muted-foreground">
          {prompt.status}
        </p>
      )}
      <form
        className="flex items-center gap-2"
        onSubmit={(event) => {
          event.preventDefault();
          send({ type: "Submit" });
        }}
      >
        <input
          ref={input}
          value={prompt.draft}
          // Not `disabled`, which would drop focus and close a phone's keyboard.
          readOnly={!prompt.editable}
          onChange={(event) => send({ type: "DraftChanged", text: event.target.value })}
          placeholder={prompt.placeholder}
          aria-label={prompt.placeholder}
          autoCapitalize="sentences"
          autoComplete="off"
          autoCorrect="off"
          spellCheck={false}
          className="h-11 min-w-0 flex-1 rounded-full bg-secondary px-4 text-lg outline-none focus-visible:ring-2 focus-visible:ring-ring"
        />
        <Button type="submit" size="icon" className="size-11 shrink-0 rounded-full" disabled={!prompt.can_send} aria-label={prompt.send_label}>
          {prompt.editable ? <ArrowUp className="size-5" /> : <LoaderCircle className="size-5 animate-spin" />}
        </Button>
      </form>
      <AccentedCharacterKeyboard onCharacterInsert={insert} language={language} className="hidden border-0 shadow-none md:flex" />
    </>
  );
}

function StoryEnding({ ending, send, done }: { ending: StoryEndingView; send: (event: StoryEvent) => void; done: () => void }) {
  return (
    <section className="flex flex-col items-center gap-4 pt-10 pb-4 motion-safe:animate-[message-in_400ms_ease-out_both]">
      <h2 className="flex w-full items-center gap-4 text-xl font-bold before:h-px before:flex-1 before:bg-border after:h-px after:flex-1 after:bg-border">
        {ending.title}
      </h2>
      <div className="flex w-full max-w-xs flex-col gap-2">
        <Button size="lg" onClick={done}>{ending.done_label}</Button>
        <Button size="lg" variant="outline" onClick={() => send({ type: "BackToChoice" })}>{ending.back_label}</Button>
        <Button size="lg" variant="ghost" onClick={() => send({ type: "Restart" })}>{ending.restart_label}</Button>
      </div>
    </section>
  );
}

function onViewportResize(changed: () => void) {
  visualViewport!.addEventListener("resize", changed);
  return () => visualViewport!.removeEventListener("resize", changed);
}

/** The height left above an on-screen keyboard, which `dvh` doesn't take out. */
function useVisibleHeight() {
  return useSyncExternalStore(onViewportResize, () => Math.round(visualViewport!.height * visualViewport!.scale));
}

const read = (player: StoryPlayer) => {
  const view = player.view();
  return { view, turns: Array.from({ length: view.turns }, (_, index) => player.turn(index)) };
};

/** Plays a story through Rust's `StoryPlayer`, shared with iOS. */
function StoryThread({
  id,
  player,
  deck,
  userInfo,
  accessToken,
}: {
  id: string;
  player: StoryPlayer;
  deck: Deck;
  userInfo: UserInfo | undefined;
  accessToken: string | undefined;
}) {
  const weapon = useWeapon();
  const navigate = useNavigate();
  const [{ view, turns }, setShown] = useState(() => read(player));
  const [speaking, setSpeaking] = useState<Speaking>();
  const language = deck.get_target_language();
  const send = (event: StoryEvent) => {
    const effects = player.send(event);
    const next = read(player);
    setShown(next);
    for (const effect of effects) {
      if (effect.type === "Speak") {
        setSpeaking((last) => ({ turn: effect.turn, line: effect.line, count: (last?.count ?? 0) + 1 }));
        // Ready before it's asked for. A failure is met again, and shown, when it plays.
        if (next.view.next_audio) get_audio(next.view.next_audio, accessToken).catch(() => {});
      } else if (effect.type === "Finished") void weapon.finish_story(language, effect.story, effect.ending);
      else
        match_story_choice(effect.request, accessToken).then(
          (reply) => send({ type: "Matched", reply }),
          () => send({ type: "MatchFailed" }),
        );
    }
  };
  const latestSend = useRef(send);
  useEffect(() => {
    latestSend.current = send;
  });

  useEffect(() => {
    latestSend.current({ type: "Restart" });
  }, []);

  const latest = useRef<HTMLElement>(null);
  const end = useRef<HTMLDivElement>(null);
  const bar = useRef<HTMLDivElement>(null);
  // Room for a new turn to go to the top; without it blank over the keyboard.
  const visibleHeight = useVisibleHeight();
  const room = view.continue_label ? "100dvh" : `${visibleHeight}px`;
  const spoken = speaking?.count;
  const shown = useRef({ turns: view.turns, spoken });
  useEffect(() => {
    const before = shown.current;
    shown.current = { turns: view.turns, spoken };
    const behavior = matchMedia("(prefers-reduced-motion: reduce)").matches ? "auto" : "smooth";
    if (before.turns !== view.turns) {
      // The player's own words go to the top, and the scene arrives under them.
      latest.current!.scrollIntoView({ block: "start", behavior });
    } else if (before.spoken !== spoken) {
      // Up just enough to show the new line and what follows, but not past its start.
      const line = Array.from(latest.current!.querySelectorAll("[data-line]")).pop()!.getBoundingClientRect();
      const below = end.current!.getBoundingClientRect().bottom - (bar.current?.getBoundingClientRect().top ?? innerHeight);
      const by = Math.min(below + 16, line.top - 16);
      if (by > 0) scrollBy({ top: by, behavior });
    }
  }, [view.turns, spoken]);

  const back = () => navigate("/stories");
  return (
    <TopPageLayout userInfo={userInfo} headerProps={{ backButton: { label: view.title, onBack: back } }} footer={false}>
      <main className="mx-auto flex w-full max-w-2xl flex-1 flex-col px-2 sm:px-5" data-page="story">
        {/* `clip`, since a hidden overflow would keep the composer from sticking. */}
        <Card variant="opaque" className="flex-1 gap-0 overflow-clip py-0">
          <div className="flex flex-col gap-4 p-4">
            <StoryCover deck={deck} id={id} />
            <div className="flex flex-col gap-1 text-center">
              <h1 className="text-3xl font-bold">
                <TargetLanguageText language={language}>{view.title}</TargetLanguageText>
              </h1>
              <p className="text-muted-foreground">{view.title_translation}</p>
            </div>
            {view.new_words.length > 0 && (
              <section className="flex flex-col gap-2 rounded-xl bg-secondary/60 p-4">
                <h2 className="text-sm font-semibold text-muted-foreground">{view.new_words_title}</h2>
                <dl className="flex flex-wrap gap-x-5 gap-y-1">
                  {view.new_words.map((word) => (
                    <div key={word.word} className="flex gap-1.5">
                      <dt className="font-semibold">
                        <TargetLanguageText language={language}>{word.word}</TargetLanguageText>
                      </dt>
                      <dd className="text-muted-foreground">{word.meaning}</dd>
                    </div>
                  ))}
                </dl>
              </section>
            )}
            {view.tap_hint && <p className="text-center text-sm text-balance text-muted-foreground">{view.tap_hint}</p>}
          </div>
          <div role="log" className="flex flex-1 flex-col px-3 pb-6 sm:px-4">
            {turns.map((turn, index) => {
              const last = index === view.turns - 1;
              return (
                <section
                  key={index}
                  ref={last ? latest : undefined}
                  className="flex scroll-mt-2 flex-col gap-1.5"
                  style={{ minHeight: last && view.turns > 1 ? `calc(${room} - 8rem)` : undefined }}
                >
                  <StoryTurn
                    said={turns[index - 1]?.said}
                    turn={turn}
                    speaking={speaking?.turn === index ? speaking : undefined}
                    language={language}
                    deck={deck}
                    accessToken={accessToken}
                    onTranslate={(line) => send({ type: "LineTapped", turn: index, line })}
                  />
                  {last && view.prompt && <StoryChoices prompt={view.prompt} language={language} send={send} />}
                  {last && view.ending && <StoryEnding ending={view.ending} send={send} done={back} />}
                  {last && <div ref={end} />}
                </section>
              );
            })}
          </div>
          {!view.ending && (
            <div ref={bar} className="sticky bottom-0 flex flex-col gap-2 border-t bg-card p-3 pb-[max(0.75rem,env(safe-area-inset-bottom))]">
              {view.prompt && <StoryComposer prompt={view.prompt} language={language} send={send} />}
              {view.continue_label && (
                // Focused, so that Enter reads on.
                <Button autoFocus className="h-11 rounded-full text-lg" onClick={() => send({ type: "NextLine" })}>
                  {view.continue_label}
                </Button>
              )}
            </div>
          )}
        </Card>
      </main>
    </TopPageLayout>
  );
}

function Story({ deck, id, userInfo, accessToken }: { deck: Deck; id: string; userInfo: UserInfo | undefined; accessToken: string | undefined }) {
  // Opened once: a deck that updates mid-story mustn't restart it.
  const [player] = useState(() => deck.story(id));
  if (!player) return <Navigate to="/stories" replace />;
  return <StoryThread id={id} player={player} deck={deck} userInfo={userInfo} accessToken={accessToken} />;
}

export function StoriesPage() {
  const { id } = useParams();
  return (
    <DeckPage>
      {({ deck, targetLanguage, userInfo, accessToken }) =>
        id ? (
          <Story key={`${targetLanguage}-${id}`} deck={deck} id={id} userInfo={userInfo} accessToken={accessToken} />
        ) : (
          <StoryList key={targetLanguage} deck={deck} userInfo={userInfo} />
        )
      }
    </DeckPage>
  );
}
