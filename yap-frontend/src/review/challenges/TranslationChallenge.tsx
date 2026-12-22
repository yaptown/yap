import { t } from "@/lib/i18n";
import {
  memo,
  createContext,
  useContext,
  type ReactNode,
  useState,
  useEffect,
  useRef,
  useCallback,
  forwardRef,
  useImperativeHandle,
  useMemo,
} from "react";
import { PendingReview } from "@/review/challenges/pending-review";
import { reportAutogradeFailure } from "@/core/instrument";
import { MoviePosterGrid } from "./MoviePosterGrid";
import { ProperNounGroups } from "./ProperNounGroups";
import {
  type TranslateComprehensibleSentence,
  type ManualTranslationGrade,
  type DefinitionView,
  type ReviewDefinition,
  autograde_translation,
  translation_pending_slot,
  translation_start,
  translation_resume,
  translation_transition,
  translation_view,
  translation_can_submit,
  type TranslationState,
  type TranslationEvent,
  type TranslationStep,
  type TranslationGradeItemView,
  get_app_version,
  type Language,
  type Deck,
  report_issue_copy,
} from "../../../../yap-frontend-rs/pkg/yap_frontend_rs";

import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { ChallengeCard } from "./ChallengeCard";
import {
  Collapsible,
  CollapsibleContent,
  CollapsibleTrigger,
} from "@/components/ui/collapsible";
import {
  AnimatePresence,
  MotionConfig,
  motion,
  useMotionValue,
  useTransform,
  useAnimation as animationControls,
  type PanInfo,
} from "framer-motion";
import { Check, X } from "lucide-react";
import { AudioButton } from "../../audio/AudioButton";
import { VideoClipPlayer } from "../../audio/VideoClipPlayer";
import { ReportIssueModal } from "./ReportIssueModal";
import { playSoundEffect } from "@/lib/sound-effects";
import { useBackground } from "../../components/background-context";
import { languageToLangAttr } from "@/lib/utils";
import { TargetLanguageText } from "../../components/TargetLanguageText";
import { MorphemeBreakdown, type BreakdownRow } from "../MorphemeBreakdown";
import {
  AnswerLine,
  ChallengeSentence,
  ReportIssueLink,
  SentenceVerdict,
  TranslationVerdict,
  type TranslationVerdictData,
} from "./translation-verdict";

interface SentenceChallengeProps {
  sentence: TranslateComprehensibleSentence;
  initialState?: TranslationState;
  initialText?: string;
  onComplete: (
    grade: ManualTranslationGrade | { perfect: string | null },
    hintedLiteralIndices: number[],
    submission: string,
    completedAtMs: number,
  ) => boolean;
  pendingReviewScope: string;
  accessToken: string | undefined;
  targetLanguage: Language;
  nativeLanguage: Language;
  autoplayed: boolean;
  setAutoplayed: () => void;
  deck: Deck;
  totalReviewsCompleted: bigint;
}

type GradeItem = TranslationGradeItemView;

interface SwipeablePhraseProps {
  item: GradeItem;
  onSwipe: (remembered: boolean) => void;
  isSelected?: boolean;
  targetLanguage: Language;
}

export interface SwipeableWordHandle {
  handleButtonClick: (remembered: boolean) => void;
}

const SwipeablePhrase = forwardRef<SwipeableWordHandle, SwipeablePhraseProps>(
  ({ item, onSwipe, isSelected = false, targetLanguage }, ref) => {
    const status =
      item.grade === undefined ? undefined : item.grade === "Remembered";
    const x = useMotionValue(0);
    const controls = animationControls();
    const { bumpBackground } = useBackground();

    // Interpolate only the opacity; CSS resolves the shared palette hue.
    const background = useTransform(x, (value) => {
      const color = value < 0 ? "--negative" : "--positive";
      const opacity = Math.min(Math.abs(value) / 150, 1) * 20;
      return `color-mix(in oklch, var(${color}) ${opacity}%, transparent)`;
    });

    const handleDragEnd = async (
      _event: MouseEvent | TouchEvent | PointerEvent,
      info: PanInfo,
    ) => {
      const velocityThreshold = 5;
      const positionThreshold = 50;

      if (
        info.velocity.x < -velocityThreshold ||
        (info.velocity.x > velocityThreshold &&
          info.offset.x < -positionThreshold)
      ) {
        await controls.start({ x: -60 });
        onSwipe(false);
      } else if (
        info.velocity.x > velocityThreshold ||
        (info.velocity.x < -velocityThreshold &&
          info.offset.x > positionThreshold)
      ) {
        await controls.start({ x: 60 });
        onSwipe(true);
      }
    };

    const handleButtonClick = useCallback(
      async (remembered: boolean) => {
        bumpBackground(30.0);
        if (remembered) {
          await controls.start({ x: 60 });
          onSwipe(true);
        } else {
          await controls.start({ x: -60 });
          onSwipe(false);
        }
      },
      [controls, onSwipe, bumpBackground],
    );

    useImperativeHandle(
      ref,
      () => ({
        handleButtonClick,
      }),
      [handleButtonClick],
    );

    useEffect(() => {
      if (status === true) {
        controls.start({ x: 60 });
      } else if (status === false) {
        controls.start({ x: -60 });
      } else {
        controls.start({ x: 0 });
      }
    }, [status, controls]);

    return (
      <motion.div
        className="relative flex items-center gap-3"
        initial={{ opacity: 0, scale: 0.8 }}
        animate={{ opacity: 1, scale: 1 }}
        transition={{ duration: 0.2 }}
        data-word-index
      >
        <button
          onClick={() => handleButtonClick(false)}
          className="p-2 rounded-full hover:bg-negative-surface transition-colors"
          aria-label={t("translation-challenge-mark-as-forgot")}
        >
          <X className="w-5 h-5 text-negative" />
        </button>

        <div className="flex-1 relative overflow-hidden">
          <motion.div
            drag="x"
            dragConstraints={{ left: -60, right: 60 }}
            onDragEnd={handleDragEnd}
            style={{ x, background }}
            animate={controls}
            className={`relative px-6 py-3 bg-card border rounded-lg cursor-grab active:cursor-grabbing select-none ${
              isSelected ? "ring-2 ring-primary" : ""
            }`}
          >
            <p className="text-lg font-medium text-center">
              <TargetLanguageText language={targetLanguage}>
                {item.label}
              </TargetLanguageText>
            </p>
          </motion.div>
        </div>

        <button
          onClick={() => handleButtonClick(true)}
          className="p-2 rounded-full hover:bg-positive-surface transition-colors"
          aria-label={t("translation-challenge-mark-as-remembered")}
        >
          <Check className="w-5 h-5 text-positive" />
        </button>
      </motion.div>
    );
  },
);

SwipeablePhrase.displayName = "SwipeablePhrase";

interface PhraseStatusesProps {
  selectedPhraseIndex: number;
  setSelectedPhraseIndex: (index: number) => void;
  gradeItems: GradeItem[];
  phraseRefs: React.RefObject<Map<number, SwipeableWordHandle>>;
  handleGradeSwipe: (index: number, remembered: boolean) => void;
  openByDefault: boolean;
  title: string;
  subtitle: string;
  targetLanguage: Language;
}

function PhraseStatuses({
  selectedPhraseIndex,
  setSelectedPhraseIndex,
  gradeItems,
  phraseRefs,
  handleGradeSwipe,
  openByDefault,
  title,
  subtitle,
  targetLanguage,
}: PhraseStatusesProps) {
  const [isAnswerOpen, setIsAnswerOpen] = useState(openByDefault);

  useEffect(() => {
    if (isAnswerOpen && selectedPhraseIndex === -1 && gradeItems.length > 0) {
      setSelectedPhraseIndex(0);
    }
  }, [
    isAnswerOpen,
    selectedPhraseIndex,
    gradeItems.length,
    setSelectedPhraseIndex,
  ]);

  return (
    <Collapsible open={isAnswerOpen} onOpenChange={setIsAnswerOpen}>
      <CollapsibleTrigger asChild>
        <Button variant="ghost" className="w-full justify-between p-0">
          <span className="text-sm font-medium">{title}</span>
          <span className="text-xs text-muted-foreground">
            {isAnswerOpen ? t("common-hide") : t("common-show")}
          </span>
        </Button>
      </CollapsibleTrigger>
      <CollapsibleContent>
        <div className="text-center space-y-1">
          <p className="text-sm font-medium text-muted-foreground pb-2">
            {subtitle}
          </p>
        </div>

        <div className="space-y-2">
          {gradeItems.map((item, index: number) => (
            <div key={index}>
              <SwipeablePhrase
                ref={(el) => {
                  if (el) {
                    phraseRefs.current.set(index, el);
                  } else {
                    phraseRefs.current.delete(index);
                  }
                }}
                item={item}
                onSwipe={(remembered) => handleGradeSwipe(index, remembered)}
                isSelected={selectedPhraseIndex === index}
                targetLanguage={targetLanguage}
              />
            </div>
          ))}
        </div>
      </CollapsibleContent>
    </Collapsible>
  );
}

export function GramDefinitionDisplay({
  definition,
  breakdown,
  targetLanguage,
}: {
  definition: DefinitionView;
  breakdown?: BreakdownRow[] | null;
  targetLanguage: Language;
}) {
  const hasBreakdown = !!breakdown && breakdown.length > 0;
  const wordText = definition.headword;

  const header = (
    <div className="flex items-start min-w-0 max-w-full">
      {hasBreakdown ? (
        <MorphemeBreakdown
          breakdown={breakdown!}
          targetLanguage={targetLanguage}
          className="text-sm"
        />
      ) : (
        <p className="text-sm font-semibold">
          <TargetLanguageText language={targetLanguage}>
            {wordText}
          </TargetLanguageText>
        </p>
      )}
      <span className="text-sm font-semibold ml-1">:</span>
    </div>
  );

  const body = (
    <div className="space-y-2 grow basis-56 min-w-0">
      {definition.senses.map((sense, index) => (
        <div key={index} className="flex flex-col gap-1">
          <p className="text-sm">
            {sense.meaning}
            {sense.note && (
              <span className="text-muted-foreground"> {sense.note}</span>
            )}
          </p>
          {sense.example && (
            <div className="text-xs text-muted-foreground">
              <p className="italic">
                <TargetLanguageText language={targetLanguage}>
                  "{sense.example.target}"
                </TargetLanguageText>
              </p>
              <p>"{sense.example.native}"</p>
            </div>
          )}
        </div>
      ))}
    </div>
  );

  return (
    // Wrapping row: the definition sits beside the word when it can still get a
    // readable width, and drops to its own full-width line under a wide
    // breakdown instead of being squeezed into a sliver.
    <div className="p-3 px-5 flex flex-wrap items-start gap-x-3 gap-y-1">
      {header}
      {body}
    </div>
  );
}

// Definitions of the words the learner tapped, newest first. Each opens up under
// the sentence in the tapped word's own colour, with a flash to draw the eye.
// Ones restored from a saved draft are simply there.
function TappedDefinitions({
  definitions,
  targetLanguage,
}: {
  definitions: ReviewDefinition[];
  targetLanguage: Language;
}) {
  return (
    <MotionConfig reducedMotion="user">
      <AnimatePresence initial={false}>
        {definitions.map((entry, i) => (
          <motion.div
            key={definitions.length - i}
            data-tapped-definition
            className="overflow-hidden"
            initial={{ height: 0, opacity: 0 }}
            animate={{ height: "auto", opacity: 1 }}
            transition={{ duration: 0.3, ease: "easeOut" }}
          >
            <div className="pt-3">
              <motion.div
                className="relative overflow-hidden rounded-lg bg-caution-surface"
                initial={{ scale: 0.92 }}
                animate={{ scale: 1 }}
                transition={{ duration: 0.3, ease: "easeOut" }}
              >
                <motion.div
                  className="absolute inset-0 bg-caution pointer-events-none"
                  initial={{ opacity: 0.4 }}
                  animate={{ opacity: 0 }}
                  transition={{ duration: 1, ease: "easeOut", delay: 0.2 }}
                />
                <GramDefinitionDisplay
                  definition={entry.definition}
                  breakdown={entry.breakdown}
                  targetLanguage={targetLanguage}
                />
              </motion.div>
            </div>
          </motion.div>
        ))}
      </AnimatePresence>
    </MotionConfig>
  );
}

// Recursive reducer effects are not covered by React Compiler; compare every prop, including actions.
export const TranslationChallenge = memo(function TranslationChallenge({
  sentence,
  initialState,
  initialText,
  onComplete,
  accessToken,
  targetLanguage,
  nativeLanguage,
  autoplayed,
  setAutoplayed,
  deck,
  totalReviewsCompleted,
  pendingReviewScope,
}: SentenceChallengeProps) {
  const course = useMemo(
    () => ({ targetLanguage, nativeLanguage }),
    [targetLanguage, nativeLanguage],
  );
  const [storage] = useState(() =>
    initialState
      ? undefined
      : new PendingReview<TranslationState>(
          translation_pending_slot(
            sentence,
            pendingReviewScope,
            get_app_version(),
            totalReviewsCompleted,
          ),
          (payload) =>
            translation_resume(payload as TranslationState, sentence, course).state,
        ),
  );
  const [state, setState] = useState<TranslationState>(
    () =>
      initialState ??
      storage?.load() ??
      translation_start(),
  );
  const stateRef = useRef(state);
  const view = useMemo(
    () => translation_view(state, sentence, course),
    [state, sentence, course],
  );
  const editing = state.phase.type === "Editing";
  const correctTranslation = view.correct_translation ?? "";
  const gradeItems = view.grade_section?.items ?? [];
  const canContinue = view.can_continue;
  const verdict: TranslationVerdictData | null = view.verdict
    ? {
        correctTranslation: view.verdict.correct_translation,
        isPerfect: view.verdict.perfect,
        encouragement: view.verdict.encouragement ?? null,
        explanation: view.verdict.explanation ?? null,
        autogradingError: view.verdict.autograding_error ?? null,
        headline: view.verdict.headline,
        correctLabel: view.correct_label,
      }
    : null;
  const [hasClip, setHasClip] = useState(false);
  const movieData = useMemo(() => deck.sentence_posters(
    sentence.movie_titles.map(([id]) => id), sentence.target_language,
  ), [deck, sentence.movie_titles, sentence.target_language]);
  const issueCopy = useMemo(() => report_issue_copy(), []);
  const [selectedPhraseIndex, setSelectedPhraseIndex] = useState(-1);
  const [showReportModal, setShowReportModal] = useState(false);
  const gradingGenerationRef = useRef(0);
  const phraseRefs = useRef<Map<number, SwipeableWordHandle>>(new Map());
  const { bumpBackground } = useBackground();
  const applyStep = useCallback(
    function apply(step: TranslationStep) {
      stateRef.current = step.state;
      setState(step.state);
      storage?.save(step.state);
      for (const effect of step.effects) {
        switch (effect.type) {
          case "Autograde": {
            bumpBackground(30.0);
            const generation = ++gradingGenerationRef.current;
            void autograde_translation(
              sentence.target_language,
              effect.submission,
              sentence.native_translations,
              sentence.target_language_literals,
              sentence.unique_target_language_phrases,
              accessToken,
              course,
              sentence.gram_definitions_for_lookup,
              new Uint32Array(sentence.literal_gram_indices),
              sentence.phrase_definitions,
              sentence.primary_expression,
              new Uint32Array(sentence.primary_literal_indices ?? []),
              sentence.movie_titles,
            )
              .then((response) => {
                if (generation !== gradingGenerationRef.current) return;
                if (response.autograding_error)
                  reportAutogradeFailure(
                    "translation",
                    response.autograding_error,
                  );
                apply(
                  translation_transition(
                    stateRef.current,
                    { type: "Graded", response },
                    sentence,
                    course,
                  ),
                );
              })
              .catch((error) => {
                if (generation !== gradingGenerationRef.current) return;
                const message =
                  error instanceof Error
                    ? error.message
                    : t("translation-challenge-failed-to-grade-automatically");
                reportAutogradeFailure("translation", message);
                apply(
                  translation_transition(
                    stateRef.current,
                    { type: "GradingFailed", message },
                    sentence,
                    course,
                  ),
                );
              });
            break;
          }
          case "PlaySound":
            playSoundEffect(
              effect.sound === "AiDoneGrading" ? "aiDoneGrading" : "perfect",
            );
            break;
          case "Complete": {
            const accepted = onComplete(
              effect.outcome.type === "Perfect"
                ? { perfect: null }
                : effect.outcome.grade,
              effect.hinted_literal_indices,
              effect.submission,
              effect.completed_at_ms,
            );
            if (accepted) {
              storage?.clear();
              bumpBackground(30.0);
              window.scrollTo({ top: 0, behavior: "smooth" });
            }
            break;
          }
        }
      }
    },
    [storage, sentence, course, accessToken, bumpBackground, onComplete],
  );
  const send = useCallback(
    (event: TranslationEvent) => {
      if (event.type === "CancelGrading") gradingGenerationRef.current++;
      applyStep(translation_transition(stateRef.current, event, sentence, course));
    },
    [applyStep, sentence, course],
  );
  const resumeStep = useRef(() =>
    applyStep(translation_resume(stateRef.current, sentence, course)),
  );
  useEffect(() => {
    const generation = gradingGenerationRef;
    resumeStep.current();
    return () => {
      generation.current++;
    };
  }, []);
  const handleWordTap = (index: number) => send({ type: "WordTapped", index });
  const handleContinue = useCallback(() => send({ type: "Continue" }), [send]);
  const handleGradeSwipe = useCallback(
    (index: number, remembered: boolean) => {
      send({
        type: "ItemGraded",
        item_index: index,
        grade: remembered ? "Remembered" : "Forgot",
      });
    },
    [send],
  );

  // Keyboard shortcuts
  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Enter" && view.verdict) {
        e.preventDefault();
        handleContinue();
      } else if (e.key === "ArrowRight" && view.verdict && canContinue) {
        e.preventDefault();
        handleContinue();
        return;
      }

      const hasGradeItems =
        view.verdict && view.grade_section && gradeItems.length > 0;

      if (hasGradeItems) {
        const itemCount = gradeItems.length;

        switch (e.key) {
          case "ArrowUp":
            e.preventDefault();
            setSelectedPhraseIndex((prev) => {
              if (prev <= 0) return itemCount - 1;
              return prev - 1;
            });
            break;

          case "ArrowDown":
            e.preventDefault();
            setSelectedPhraseIndex((prev) => {
              if (prev >= itemCount - 1) return 0;
              return prev + 1;
            });
            break;

          case "ArrowLeft":
            e.preventDefault();
            if (selectedPhraseIndex >= 0 && selectedPhraseIndex < itemCount) {
              const ref = phraseRefs.current.get(selectedPhraseIndex);
              ref?.handleButtonClick(false);
            }
            break;

          case "ArrowRight":
            e.preventDefault();
            if (selectedPhraseIndex >= 0 && selectedPhraseIndex < itemCount) {
              const ref = phraseRefs.current.get(selectedPhraseIndex);
              ref?.handleButtonClick(true);
            }
            break;
        }
      }
    };

    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [
    handleContinue,
    selectedPhraseIndex,
    handleGradeSwipe,
    canContinue,
    view.verdict,
    view.grade_section,
    gradeItems.length,
  ]);

  const content = (
    <div className="flex flex-col flex-1 justify-between">
      <div className="flex flex-1 flex-col gap-2">
        <ChallengeCard mode="review" className="p-5 relative gap-2">
          {view.badge && (
            <Badge className="absolute -top-2 -left-2 -rotate-12 z-10 shadow-sm text-sm">
              {view.badge}
            </Badge>
          )}
          <div className="space-y-6">
            <div>
              <div className="flex items-start gap-3">
                <div className="flex-1 pt-2">
                  <ChallengeSentence
                    words={view.words}
                    chunks={view.chunks}
                    onWordTap={handleWordTap}
                    targetLanguage={targetLanguage}
                  />
                </div>
                <AudioButton
                  audioRequest={sentence.audio}
                  accessToken={accessToken}
                  autoPlay={!editing && !hasClip}
                  autoplayed={autoplayed}
                  setAutoplayed={setAutoplayed}
                  variant="default"
                  className="h-14 w-14 shrink-0 rounded-full bg-primary hover:bg-primary/90 shadow-lg shadow-primary/30 [&_svg]:fill-current"
                />
              </div>
              <TappedDefinitions
                definitions={view.tapped_definitions}
                targetLanguage={targetLanguage}
              />
            </div>

            <AnswerLine
              label={view.answer_label}
              tone={view.verdict?.headline.tone}
            >
              {editing ? (
                <TranslationDraftInput />
              ) : (
                <p>{view.submission}</p>
              )}
            </AnswerLine>

            {editing && (
              <ProperNounGroups
                groups={view.proper_nouns}
                targetLanguage={targetLanguage}
              />
            )}

            {view.is_grading && (
              <SentenceVerdict
                grading
                correctLabel={view.correct_label}
                correct={correctTranslation}
                isPerfect={false}
                targetLanguage={targetLanguage}
              />
            )}

            {verdict && (
              <>
                <TranslationVerdict
                  verdict={verdict}
                  targetLanguage={targetLanguage}
                />

                {view.grade_section && (
                  <PhraseStatuses
                    gradeItems={gradeItems}
                    phraseRefs={phraseRefs}
                    handleGradeSwipe={handleGradeSwipe}
                    selectedPhraseIndex={selectedPhraseIndex}
                    setSelectedPhraseIndex={setSelectedPhraseIndex}
                    openByDefault={view.grade_section.open_by_default}
                    title={view.grade_section.title}
                    subtitle={view.grade_section.subtitle}
                    targetLanguage={targetLanguage}
                  />
                )}
              </>
            )}

            {/* The clip sits under the answer area: it's secondary to the
                sentence being translated, not the headline. */}
            <VideoClipPlayer
              language={targetLanguage}
              text={sentence.target_language}
              accessToken={accessToken}
              autoPlay={!editing}
              autoplayed={autoplayed}
              setAutoplayed={setAutoplayed}
              onClipChange={setHasClip}
              deck={deck}
            />
          </div>
          {view.forgotten_definitions.length > 0 && (
            <div className="space-y-2">
              {view.forgotten_definitions.map((entry, i) => (
                <GramDefinitionDisplay
                  key={i}
                  definition={entry.definition}
                  breakdown={entry.breakdown}
                  targetLanguage={targetLanguage}
                />
              ))}
            </div>
          )}
        </ChallengeCard>

        {/* Movie posters - hidden after grading */}
        {editing && <MoviePosterGrid movieData={movieData} deck={deck} />}

        <ReportIssueLink
          label={issueCopy.menu_label}
          onClick={() => setShowReportModal(true)}
        />
      </div>

      <div className="sticky bottom-0">
        {editing ? (
          <TranslationDraftSubmit />
        ) : view.is_grading ? (
          <div className="flex gap-2">
            <Button className="flex-1 h-14 text-lg" size="lg" disabled>
              {view.submit_label}
            </Button>
            <Button
              variant="ghost"
              size="icon"
              className="h-14 w-14"
              onClick={() => {
                send({ type: "CancelGrading" });
              }}
            >
              <X className="h-5 w-5" />
            </Button>
          </div>
        ) : (
          <Button
            onClick={handleContinue}
            className="w-full h-14 text-lg"
            size="lg"
            disabled={!canContinue}
          >
            <span className="relative flex items-center justify-center">
              {view.continue_label}
              <span className="absolute left-full ml-2 text-sm text-muted-foreground hide-keyboard-hint-mobile">
                (⏎)
              </span>
            </span>
          </Button>
        )}
      </div>

      <ReportIssueModal
        subject={{ Translation: sentence }}
        open={showReportModal}
        onOpenChange={setShowReportModal}
        targetLanguage={targetLanguage}
      />
    </div>
  );
  return (
    <TranslationDraft
      initialText={view.submission ?? initialText ?? ""}
      editing={editing}
      nativeLanguage={nativeLanguage}
      placeholder={view.placeholder}
      submitLabel={view.submit_label}
      send={send}
    >
      {content}
    </TranslationDraft>
  );
});

// The parent projects the challenge once; only these small consumers subscribe
// to the local draft. Keeping the provider mounted also retains cancelled drafts.
const TranslationDraftContext = createContext<{
  input: ReactNode;
  submit: ReactNode;
} | null>(null);

function TranslationDraft({ initialText, editing, nativeLanguage, placeholder, submitLabel, send, children }: {
  initialText: string;
  editing: boolean;
  nativeLanguage: Language;
  placeholder: string;
  submitLabel: string;
  send: (event: TranslationEvent) => void;
  children: ReactNode;
}) {
  const [userTranslation, setUserTranslation] = useState(initialText);
  const inputRef = useRef<HTMLTextAreaElement>(null);
  const canSubmit = translation_can_submit(userTranslation);
  const handleCheckAnswer = useCallback(
    () => send({ type: "Submit", text: userTranslation, now_ms: Date.now() }),
    [send, userTranslation],
  );
  useEffect(() => {
    const timer = setTimeout(() => inputRef.current?.focus(), 100);
    return () => clearTimeout(timer);
  }, []);
  useEffect(() => {
    if (!editing) return;
    const key = (event: KeyboardEvent) => {
      if (event.key !== "Enter") return;
      event.preventDefault();
      if (canSubmit) handleCheckAnswer();
    };
    window.addEventListener("keydown", key);
    return () => window.removeEventListener("keydown", key);
  }, [editing, canSubmit, handleCheckAnswer]);
  return <TranslationDraftContext.Provider value={{
    input: <textarea ref={inputRef} lang={languageToLangAttr(nativeLanguage)}
      placeholder={placeholder} value={userTranslation}
      onChange={(event) => setUserTranslation(event.target.value)}
      className="block w-full resize-none bg-transparent outline-none placeholder:text-muted-foreground field-sizing-content" rows={1} />,
    submit: <Button onClick={handleCheckAnswer} className="w-full mt-4 h-14 text-lg"
      size="lg" disabled={!canSubmit}>{submitLabel}</Button>,
  }}>{children}</TranslationDraftContext.Provider>;
}

function TranslationDraftInput() {
  return useContext(TranslationDraftContext)!.input;
}
function TranslationDraftSubmit() {
  return useContext(TranslationDraftContext)!.submit;
}
