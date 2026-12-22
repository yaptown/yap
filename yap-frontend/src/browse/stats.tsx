import { lazy, Suspense } from "react";
import { Link } from "react-router-dom";
import { ChevronRight, Flame } from "lucide-react";
import type { StatsScreenView } from "../../../yap-frontend-rs/pkg";
import { Card } from "../components/ui/card";
import { Progress } from "../components/ui/progress";
import { cn } from "@/lib/utils";
import { ActivityCalendar } from "./ActivityCalendar";
import { CardSummaryList } from "./CardSummaryList";

const ReviewTotalChart = lazy(() =>
  import("./ReviewTotalChart").then((module) => ({
    default: module.ReviewTotalChart,
  })),
);

export function Stats({
  view,
  timestampMs,
}: {
  view: StatsScreenView;
  timestampMs: number;
}) {
  return (
    <main className="flex flex-col gap-6 py-4">
      <h1 className="text-2xl font-bold">{view.title}</h1>
      <Summary view={view} />
      <ActivityCalendar view={view.activity} />
      <div className="grid gap-4 sm:grid-cols-3">
        <ListLink to="/due" title={view.due.title} label={view.due.label} />
        <ListLink
          to="/your-cards"
          title={view.your_cards.title}
          label={view.your_cards.label}
        />
        <ListLink
          to="/assumed-known"
          title={view.assumed_known.title}
          label={view.assumed_known.label}
        />
      </div>
      {view.difficult && (
        <section className="flex flex-col gap-3">
          <h2 className="text-lg font-semibold">{view.difficult.title}</h2>
          <p className="text-sm text-muted-foreground">{view.difficult.note}</p>
          <CardSummaryList
            cards={view.difficult.cards}
            targetLanguage={view.target_language}
            timestampMs={timestampMs}
          />
        </section>
      )}
      <AllTime view={view.all_time} />
    </main>
  );
}

// The two numbers to be proud of sit straight on the background, larger than
// anything in the cards below.
function Summary({
  view: { streak, vocabulary },
}: {
  view: StatsScreenView;
}) {
  return (
    <section className="flex flex-col gap-4">
      <div className="grid grid-cols-2 gap-4">
        <div className="flex flex-col gap-1">
          <h2 className="text-sm text-muted-foreground">{streak.title}</h2>
          <p className="flex items-center gap-2 text-4xl font-bold tracking-tight sm:text-5xl">
            <Flame
              aria-hidden
              className={cn(
                "size-[0.8em] shrink-0",
                streak.days > 0
                  ? "fill-caution text-caution"
                  : "text-muted-foreground",
              )}
            />
            {streak.days_label}
          </p>
          <p className="text-sm text-muted-foreground">{streak.today_label}</p>
        </div>
        <div className="flex flex-col gap-1">
          <h2 className="text-sm text-muted-foreground">{vocabulary.title}</h2>
          <p className="text-4xl font-bold tracking-tight tabular-nums sm:text-5xl">
            {vocabulary.percent_label}
          </p>
          <p className="text-sm text-muted-foreground">{vocabulary.caption}</p>
          <Progress
            value={vocabulary.percent}
            aria-label={vocabulary.title}
            className="mt-1"
          />
        </div>
      </div>
      <p className="text-sm text-muted-foreground">{vocabulary.explanation}</p>
    </section>
  );
}

function AllTime({ view }: { view: StatsScreenView["all_time"] }) {
  return (
    <Card variant="light" className="p-4 gap-4">
      <h2 className="text-sm font-semibold text-muted-foreground">
        {view.title}
      </h2>
      <div className="grid grid-cols-2 gap-4">
        {view.totals.map((total) => (
          <div key={total.caption}>
            <p className="text-lg font-semibold tabular-nums">{total.value}</p>
            <p className="text-sm text-muted-foreground">{total.caption}</p>
          </div>
        ))}
      </div>
      {view.reviews && (
        <div className="flex flex-col gap-2">
          <h3 className="text-sm text-muted-foreground">
            {view.reviews.title}
          </h3>
          <Suspense fallback={<div className="h-[120px]" />}>
            <ReviewTotalChart view={view.reviews} />
          </Suspense>
        </div>
      )}
    </Card>
  );
}

function ListLink({
  to,
  title,
  label,
}: {
  to: string;
  title: string;
  label: string;
}) {
  return (
    <Link
      to={to}
      className="rounded-2xl focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
    >
      <Card
        variant="raised"
        className="h-full flex-row items-center justify-between gap-3 p-4 sm:items-start"
      >
        <div className="flex min-w-0 flex-col gap-1">
          <h2 className="text-lg font-semibold leading-snug">{title}</h2>
          <p className="text-sm text-muted-foreground">{label}</p>
        </div>
        <ChevronRight
          className="h-4 w-4 shrink-0 text-muted-foreground sm:mt-1.5"
          aria-hidden
        />
      </Card>
    </Link>
  );
}
