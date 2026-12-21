import type { ReactNode } from "react";
import {
  ArrowRight,
  Headphones,
  Keyboard,
  Languages,
  MessageCircle,
  Mic,
  Sparkles,
  type LucideIcon,
} from "lucide-react";
import type { UpNextKind, UpNextView } from "../../../../yap-frontend-rs/pkg";
import { Card } from "@/components/ui/card";

const icons: Record<UpNextKind, LucideIcon> = {
  Flashcard: MessageCircle,
  Listening: Headphones,
  Pronunciation: Mic,
  Translation: Languages,
  Transcription: Keyboard,
  Other: Sparkles,
};

type Props = { children: ReactNode } & (
  | { mode: "preview"; upNext: UpNextView }
  | { mode: "review"; className?: string; onClick?: () => void }
);

// Home owns the link. Only the review host mounts controls and handles grading.
export function ChallengeCard(props: Props) {
  const preview = props.mode === "preview" ? props.upNext : undefined;
  const Icon = preview && icons[preview.kind];
  return (
    <Card
      variant="review"
      animate={props.mode === "review"}
      className={props.mode === "preview" ? "p-6 gap-0 transition-none" : props.className}
      onClick={props.mode === "review" ? props.onClick : undefined}
    >
      {preview && Icon && (
        <p className="mb-1.5 flex items-center gap-2 text-xs font-semibold uppercase tracking-[0.15em] text-muted-foreground">
          <Icon className="h-3.5 w-3.5" aria-hidden />
          {preview.eyebrow}
        </p>
      )}
      {props.children}
      {preview && (
        <span className="mt-5 flex items-center justify-between gap-2 h-12 px-5 rounded-xl bg-primary text-primary-foreground font-medium shadow-xs transition-all group-hover:bg-primary/90">
          {preview.action_label}
          <ArrowRight className="h-4 w-4 transition-transform group-hover:translate-x-0.5" aria-hidden />
        </span>
      )}
    </Card>
  );
}
