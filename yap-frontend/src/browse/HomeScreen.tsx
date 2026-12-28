import { LanguageIcon } from "@/components/LanguageIcon";
import { Link, useNavigate, useViewTransitionState } from "react-router-dom";
import {
  BookOpen,
  Check,
  ChevronDown,
  ChevronRight,
  Library,
  Search,
  Signpost,
  Zap,
  type LucideIcon,
} from "lucide-react";
import { ChallengePreview } from "@/review/challenges/ChallengeView";
import type {
  ChallengeView,
  Deck,
  DeckEvent,
  HomeScreenView,
  HomeReadingView,
  HomeStatView,
} from "../../../yap-frontend-rs/pkg";
import type { UserInfo } from "@/app/context";
import { DeckPage } from "@/app/DeckPage";
import { TopPageLayout } from "@/components/TopPageLayout";
import { Card } from "@/components/ui/card";
import { HomeCurriculum } from "@/browse/HomeCurriculum";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { WeekProgressStrip } from "@/review/WeekProgressStrip";
import { IdleScreen } from "@/review/IdleScreen";
import {
  sentenceListToSelection,
  useSentenceList,
  type SentenceList,
} from "@/browse/useSentenceList";
import { useCourseStudy, useStudyReviewView } from "@/review/course-study";

export function HomePage() {
  return <DeckPage>{(props) => <HomeScreen {...props} />}</DeckPage>;
}

type HomeProps = {
  deck: Deck;
  userInfo: UserInfo | undefined;
};

export function HomeScreen({
  view,
  ...props
}: HomeProps & { view?: HomeScreenView }) {
  return view ? (
    <HomeContent {...props} view={view} inert />
  ) : (
    <LiveHomeScreen {...props} />
  );
}

function LiveHomeScreen({ deck, userInfo }: HomeProps) {
  const study = useCourseStudy();
  const { sentenceList, setSentenceList, clearSentenceList } = useSentenceList(
    deck.get_sentence_list(),
  );
  const selection = sentenceListToSelection(sentenceList);
  const { step } = useStudyReviewView(selection);
  const view = study.getHomeView(selection);
  const prompt = step.type === "Challenge" ? step.view : undefined;
  const navigate = useNavigate();
  const addEvent = (event: DeckEvent) => {
    study.actions.addEvent(event);
    // Adding cards from Home means "I want to study these now".
    navigate("/learn");
  };
  // Switching curriculum or goal is not adding cards: it stays on Home.
  const commitSentenceList = (event: DeckEvent) => {
    study.actions.addEvent(event);
    clearSentenceList();
  };
  return (
    <HomeContent
      deck={deck}
      userInfo={userInfo}
      view={view}
      prompt={prompt}
      addEvent={addEvent}
      undoRestrictions={study.actions.undoRestrictions}
      setSentenceList={setSentenceList}
      commitSentenceList={commitSentenceList}
      setGoal={study.actions.addEvent}
    />
  );
}

function HomeContent({
  deck,
  userInfo,
  view,
  prompt,
  inert = false,
  addEvent = () => {},
  undoRestrictions = () => {},
  setSentenceList = () => {},
  commitSentenceList = () => {},
  setGoal = () => {},
}: HomeProps & {
  view: HomeScreenView;
  prompt?: ChallengeView;
  inert?: boolean;
  addEvent?: (event: DeckEvent) => void;
  undoRestrictions?: () => void;
  setSentenceList?: (selection: SentenceList) => void;
  commitSentenceList?: (event: DeckEvent) => void;
  setGoal?: (event: DeckEvent) => void;
}) {
  const navigate = useNavigate();
  const upNext = view.up_next;
  const transitioningToReview = useViewTransitionState("/learn");

  return (
    <TopPageLayout
      userInfo={userInfo}
      headerProps={{
        title: "Yap.Town",
        showSignupNag: inert ? false : undefined,
      }}
    >
      <main className="flex flex-col gap-4 py-4" aria-label={view.title}>
        {/* A tagline, not a headline: Up Next's word is the page's one
            headline. The course inside it is the course switcher. */}
        <h1 className="home-greeting pt-4 text-2xl font-medium tracking-tight">
          {view.greeting_lead}{" "}
          <button
            type="button"
            onClick={() => {
              if (!inert) navigate("/select-language");
            }}
            className="inline-flex items-baseline gap-1.5 rounded-md font-semibold decoration-muted-foreground/50 decoration-2 underline-offset-4 hover:underline focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
          >
            <LanguageIcon icon={view.course_icon} variant="bare" className="size-[1.1em] self-center" />
            {view.course_name}
            <ChevronDown
              className="h-4 w-4 self-center text-muted-foreground"
              aria-hidden
            />
          </button>
          {view.greeting_tail}
        </h1>
        {upNext.idle ? (
          <IdleScreen
            view={upNext.idle}
            deck={deck}
            addEvent={addEvent}
            undoRestrictions={undoRestrictions}
            setSentenceList={setSentenceList}
            commitSentenceList={commitSentenceList}
            showEngagementPrompts={false}
            showWeek={false}
          />
        ) : (
          // The whole card starts the review, not just its button.
          <Link
            to="/learn"
            viewTransition={upNext.kind !== "Other"}
            data-review-transition={transitioningToReview || undefined}
            className="group rounded-xl focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
          >
            <ChallengePreview home={view} prompt={prompt} />
          </Link>
        )}
        {/* Everything below Up Next is one quiet panel of progress, so the
            next thing to study stays the only card that stands out. */}
        <Card variant="light" className="p-0 gap-0 divide-y divide-border/60 overflow-hidden">
          {view.curriculum && (
            <HomeCurriculum
              view={view.curriculum}
              deck={deck}
              inert={inert}
              onChoose={commitSentenceList}
            />
          )}
          <section className="flex flex-col gap-4 p-5">
            <div className="flex items-baseline justify-between gap-4">
              <h2 className="text-lg font-semibold">{view.week.title}</h2>
              <span className="text-sm tabular-nums text-muted-foreground">
                {view.week.today.before}
                <DropdownMenu>
                  <DropdownMenuTrigger className="-mx-1 inline-flex items-baseline gap-0.5 rounded-md px-1 font-medium text-foreground hover:bg-muted/60 transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring data-[state=open]:bg-muted/60">
                    {view.week.today.emphasis}
                    <ChevronDown className="h-3.5 w-3.5 self-center text-muted-foreground" aria-hidden />
                  </DropdownMenuTrigger>
                  <DropdownMenuContent
                    align="end"
                    className="min-w-44"
                    onCloseAutoFocus={(event) => event.preventDefault()}
                  >
                    {view.week.goal_options.map((option) => (
                      <DropdownMenuItem
                        key={option.target}
                        onSelect={() => {
                          if (!inert && option.target !== view.week.daily_goal)
                            setGoal(option.event);
                        }}
                        className="py-2"
                      >
                        <span className="text-base tabular-nums">{option.minutes_label}</span>
                        <span className="text-muted-foreground">{option.label}</span>
                        {option.target === view.week.daily_goal && (
                          <Check className="ml-auto h-4 w-4 text-foreground" />
                        )}
                      </DropdownMenuItem>
                    ))}
                  </DropdownMenuContent>
                </DropdownMenu>
                {view.week.today.after}
              </span>
            </div>
            <WeekProgressStrip week={view.week.days} />
          </section>
          <Link
            to="/stats"
            className="grid grid-cols-2 gap-4 p-5 hover:bg-muted/40 transition-colors focus-visible:outline-none focus-visible:bg-muted/40"
          >
            <HomeStat stat={view.xp} icon={Zap} />
            <HomeStat stat={view.cards} icon={BookOpen} />
          </Link>
          {view.stories && <ReadingLink to="/stories" view={view.stories} icon={Signpost} />}
          <ReadingLink to="/books" view={view.books} icon={Library} />
        </Card>
        {/* Not a real field: tapping it morphs into the dictionary's search
            bar (same view-transition-name), where typing gets live results. */}
        <button
          type="button"
          aria-label={view.dictionary.title}
          onClick={() => {
            if (!inert)
              navigate("/dictionary", {
                viewTransition: true,
                state: { focusSearch: true },
              });
          }}
          className="dictionary-search flex h-11 w-full items-center gap-2 rounded-xl border border-border/60 bg-foreground/5 px-4 text-left text-muted-foreground backdrop-blur-sm hover:bg-foreground/10 transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
        >
          <Search className="h-4 w-4 shrink-0" aria-hidden />
          <span className="truncate">{view.dictionary.search_placeholder}</span>
        </button>
      </main>
    </TopPageLayout>
  );
}

function ReadingLink({ to, view, icon: Icon }: { to: string; view: HomeReadingView; icon: LucideIcon }) {
  return (
    <Link
      to={to}
      className="flex items-center gap-3 p-5 hover:bg-muted/40 transition-colors focus-visible:outline-none focus-visible:bg-muted/40"
    >
      <Icon className="h-5 w-5 shrink-0 text-muted-foreground" aria-hidden />
      <div className="flex flex-col min-w-0 flex-1">
        <p className="text-lg font-semibold">{view.title}</p>
        <p className="text-sm text-muted-foreground">{view.caption}</p>
      </div>
      <ChevronRight className="h-4 w-4 shrink-0 text-muted-foreground" aria-hidden />
    </Link>
  );
}

function HomeStat({ stat, icon: Icon }: { stat: HomeStatView; icon: LucideIcon }) {
  return (
    <div className="flex items-start gap-3 min-w-0">
      <Icon className="h-5 w-5 mt-1.5 shrink-0 text-muted-foreground" aria-hidden />
      <div className="flex flex-col min-w-0">
        <p className="text-2xl font-bold tabular-nums">{stat.value}</p>
        <p className="text-sm text-muted-foreground">{stat.caption}</p>
        {stat.note && (
          <p className="mt-1 text-xs text-muted-foreground">{stat.note}</p>
        )}
      </div>
    </div>
  );
}
