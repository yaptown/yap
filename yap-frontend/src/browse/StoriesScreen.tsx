import { useEffect, useMemo, useRef, useState } from "react";
import { Link, Navigate, useNavigate, useParams } from "react-router-dom";
import { ArrowUp, LoaderCircle } from "lucide-react";
import {
  match_story_choice,
  story_transition,
  story_view,
  type Deck,
  type FinishedStory,
  type Language,
  type StoryCardView,
  type StoryEndingView,
  type StoryEvent,
  type StoryLineView,
  type StoryPromptView,
  type StoryStep,
} from "../../../yap-frontend-rs/pkg";
import type { UserInfo } from "@/app/context";
import { DeckPage } from "@/app/DeckPage";
import { AccentedCharacterKeyboard } from "@/components/AccentedCharacterKeyboard";
import { Drawing } from "@/components/Drawing";
import { Ruby, TargetLanguageText } from "@/components/TargetLanguageText";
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

function StoryLine({ line, language, tap }: { line: StoryLineView; language: Language; tap: () => void }) {
  return (
    <button
      type="button"
      aria-expanded={line.translation !== undefined}
      onClick={tap}
      className="-mx-2 flex flex-col gap-1 rounded-lg px-2 py-1 text-left hover:bg-foreground/5 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
    >
      <span className="text-xl leading-relaxed">
        <TargetLanguageText language={language}>
          <Ruby segments={line.ruby}>{line.text}</Ruby>
        </TargetLanguageText>
      </span>
      {line.translation !== undefined && <span className="text-muted-foreground">{line.translation}</span>}
    </button>
  );
}

function StoryPrompt({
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
    <Card variant="raised" className="gap-4 p-5">
      <h2 className="font-semibold">{prompt.title}</h2>
      <ul className="flex flex-col gap-3">
        {prompt.choices.map((choice, index) => {
          const content = (
            <>
              <span>{choice.text}</span>
              {choice.answer !== undefined && (
                <span className="text-muted-foreground">
                  <TargetLanguageText language={language}>{choice.answer}</TargetLanguageText>
                </span>
              )}
            </>
          );
          return (
            <li key={index} className="flex gap-3">
              {prompt.choices_tappable ? (
                <Button
                  variant="outline"
                  className="h-auto flex-1 flex-col items-start gap-1 whitespace-normal py-3 text-left text-base font-normal"
                  onClick={() => send({ type: "ChoiceTapped", choice: index })}
                >
                  {content}
                </Button>
              ) : (
                <>
                  <span className="text-muted-foreground" aria-hidden>•</span>
                  <span className="flex flex-col gap-1">{content}</span>
                </>
              )}
            </li>
          );
        })}
      </ul>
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
          className="h-11 min-w-0 flex-1 rounded-full border border-border bg-background/60 px-4 text-base outline-none focus-visible:ring-2 focus-visible:ring-ring"
        />
        <Button type="submit" size="icon" className="h-11 w-11 shrink-0 rounded-full" disabled={!prompt.can_send} aria-label={prompt.send_label}>
          {prompt.editable ? <ArrowUp className="h-5 w-5" /> : <LoaderCircle className="h-5 w-5 animate-spin" />}
        </Button>
      </form>
      {prompt.status && (
        <p role="status" className="text-sm text-muted-foreground">
          {prompt.status}
        </p>
      )}
      {prompt.show_answers_label && (
        <Button variant="link" className="h-auto self-start p-0 text-muted-foreground" onClick={() => send({ type: "ShowAnswers" })}>
          {prompt.show_answers_label}
        </Button>
      )}
      <AccentedCharacterKeyboard onCharacterInsert={insert} language={language} className="hidden rounded-lg border bg-muted/30 p-3 md:flex" />
    </Card>
  );
}

function StoryEnding({ ending, send, done }: { ending: StoryEndingView; send: (event: StoryEvent) => void; done: () => void }) {
  return (
    <Card variant="raised" className="items-center gap-4 p-5">
      <h2 className="text-2xl font-bold">{ending.title}</h2>
      <div className="flex w-full flex-col gap-2 sm:w-auto">
        <Button size="lg" onClick={done}>{ending.done_label}</Button>
        <Button size="lg" variant="outline" onClick={() => send({ type: "BackToChoice" })}>{ending.back_label}</Button>
        <Button size="lg" variant="ghost" onClick={() => send({ type: "Restart" })}>{ending.restart_label}</Button>
      </div>
    </Card>
  );
}

/** Plays a story through Rust's `story` reducer, shared with iOS. */
function StoryPlayer({
  start,
  deck,
  userInfo,
  accessToken,
}: {
  start: StoryStep;
  deck: Deck;
  userInfo: UserInfo | undefined;
  accessToken: string | undefined;
}) {
  const weapon = useWeapon();
  const navigate = useNavigate();
  const [state, setState] = useState(start.state);
  const current = useRef(start.state);
  const { id, language } = state.story;
  const apply = (step: StoryStep) => {
    current.current = step.state;
    setState(step.state);
    for (const effect of step.effects) {
      if (effect.type === "Finished") void weapon.finish_story(language, effect.story, effect.ending);
      else
        match_story_choice(effect.request, accessToken).then(
          (reply) => send({ type: "Matched", reply }),
          () => send({ type: "MatchFailed" }),
        );
    }
  };
  const send = (event: StoryEvent) => apply(story_transition(current.current, event));
  const view = story_view(state);

  const turns = view.turns.length;
  const scene = useRef<HTMLElement>(null);
  const shown = useRef(turns);
  useEffect(() => {
    if (shown.current === turns) return;
    shown.current = turns;
    scene.current?.scrollIntoView({
      block: "start",
      behavior: matchMedia("(prefers-reduced-motion: reduce)").matches ? "auto" : "smooth",
    });
  }, [turns]);

  const back = () => navigate("/stories");
  return (
    <TopPageLayout userInfo={userInfo} headerProps={{ backButton: { label: view.title, onBack: back } }} footer={false}>
      <main className="mx-auto flex w-full max-w-2xl flex-col gap-6 p-5" data-page="story">
        <div className="overflow-hidden rounded-2xl">
          <StoryCover deck={deck} id={id} />
        </div>
        <div className="flex flex-col gap-1">
          <h1 className="text-3xl font-bold">
            <TargetLanguageText language={language}>{view.title}</TargetLanguageText>
          </h1>
          <p className="text-muted-foreground">{view.title_translation}</p>
        </div>
        {view.new_words.length > 0 && (
          <section className="flex flex-col gap-2">
            <h2 className="text-sm font-semibold">{view.new_words_title}</h2>
            <dl className="grid grid-cols-[auto_1fr] gap-x-4 gap-y-1">
              {view.new_words.map((word) => (
                <div key={word.word} className="contents">
                  <dt className="max-w-52 font-medium">
                    <TargetLanguageText language={language}>{word.word}</TargetLanguageText>
                  </dt>
                  <dd className="text-muted-foreground">{word.meaning}</dd>
                </div>
              ))}
            </dl>
          </section>
        )}
        {view.tap_hint && <p className="text-sm text-muted-foreground">{view.tap_hint}</p>}
        {view.turns.map((turn, index) => (
          <section key={index} ref={index === turns - 1 ? scene : undefined} className="flex scroll-mt-4 flex-col gap-3">
            {turn.lines.map((line, i) => (
              <StoryLine key={i} line={line} language={language} tap={() => send({ type: "LineTapped", turn: index, line: i })} />
            ))}
            {turn.said !== undefined && (
              <p className="max-w-[85%] self-end rounded-2xl rounded-br-sm bg-primary px-4 py-2 text-lg text-primary-foreground">
                <TargetLanguageText language={language}>{turn.said}</TargetLanguageText>
              </p>
            )}
          </section>
        ))}
        {view.prompt && <StoryPrompt prompt={view.prompt} language={language} send={send} />}
        {view.ending && <StoryEnding ending={view.ending} send={send} done={back} />}
      </main>
    </TopPageLayout>
  );
}

function Story({ deck, id, userInfo, accessToken }: { deck: Deck; id: string; userInfo: UserInfo | undefined; accessToken: string | undefined }) {
  // Opened once: a deck that updates mid-story mustn't restart it.
  const [start] = useState(() => deck.story(id));
  if (!start) return <Navigate to="/stories" replace />;
  return <StoryPlayer start={start} deck={deck} userInfo={userInfo} accessToken={accessToken} />;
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
