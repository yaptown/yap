import { t } from "@/lib/i18n";
import { useState } from "react";
import type {
  DailyReviewTarget,
  DeckEvent,
  GoalOptionView,
} from "../../../../yap-frontend-rs/pkg";
import { Button } from "../../components/ui/button";
import { Check } from "lucide-react";
import { raisedCard } from "@/components/raised-card";

export function DailyGoalEditor({
  target,
  options,
  addEvent,
  onSave,
}: {
  target: DailyReviewTarget;
  options: GoalOptionView[];
  addEvent: (event: DeckEvent) => void;
  onSave?: () => void;
}) {
  const [pendingTarget, setPendingTarget] = useState(target);
  return (
    <div className="flex w-full flex-col items-center gap-4">
      <div className="grid w-full grid-cols-2 gap-3">
        {options.map((option) => (
          <button
            key={option.target}
            type="button"
            aria-pressed={option.target === pendingTarget}
            onClick={() => setPendingTarget(option.target)}
            className={`${raisedCard} relative flex cursor-pointer flex-col items-center justify-center gap-0.5 rounded-xl px-6 py-2.5 text-sm font-bold [overflow-wrap:anywhere]`}
          >
            <span>{option.label}</span>
            <span className="text-xs font-normal text-muted-foreground">
              {option.duration_label}
            </span>
            {option.target === pendingTarget && (
              <Check aria-hidden className="absolute right-2 size-3.5" />
            )}
          </button>
        ))}
      </div>
      <Button
        size="sm"
        disabled={pendingTarget === target}
        onClick={() => {
          const goal = options.find(
            (option) => option.target === pendingTarget,
          );
          if (goal) addEvent(goal.event);
          onSave?.();
        }}
      >
        {t("daily-goal-editor-set-goal")}
      </Button>
    </div>
  );
}
