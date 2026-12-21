import { t } from "@/lib/i18n";
import { SentenceChunks } from "@/components/SentenceChunks";
import {
  createContext, useContext, type ReactNode, memo,
  useState, useEffect, useRef, useMemo, useCallback,
} from "react";
import { PendingReview } from "@/review/challenges/pending-review";
import { reportAutogradeFailure } from "@/core/instrument";
import { MoviePosterGrid } from "./MoviePosterGrid";
import {
  autograde_transcription,
  get_app_version,
  type TranscribeComprehensibleSentence,
  type PartGraded,
  transcription_pending_slot,
  transcription_start,
  transcription_resume,
  transcription_transition,
  transcription_view,
  transcription_can_submit,
  type TranscriptionInput,
  type TranscriptionState,
  type TranscriptionEvent,
  type TranscriptionStep,
  type VerdictView,
  type GradeOptionView,
  get_transcription_review_definitions,
  type WordGrade,
  type Language,
  type Deck,
  report_issue_copy,
} from "../../../../yap-frontend-rs/pkg/yap_frontend_rs";

import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { languageToLangAttr } from "@/lib/utils";
import { ChallengeCard } from "./ChallengeCard";
import { AudioButton } from "../../audio/AudioButton";
import { VideoClipPlayer } from "../../audio/VideoClipPlayer";
import { playSoundEffect } from "@/lib/sound-effects";
import { CantListenButton } from "./CantListenButton";
import { AudioErrorBanner } from "../../audio/AudioErrorBanner";
import { ReportIssueLink, SentenceVerdict } from "./translation-verdict";
import { AccentedCharacterKeyboard } from "../../components/AccentedCharacterKeyboard";
import { MobileKeyboardTip } from "../../components/MobileKeyboardTip";
import {
  Collapsible,
  CollapsibleContent,
  CollapsibleTrigger,
} from "@/components/ui/collapsible";
import { useBackground } from "../../components/background-context";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { X } from "lucide-react";
import { ReportIssueModal } from "./ReportIssueModal";
import { InlineTextarea } from "../../components/ui/textarea";
import { GramDefinitionDisplay } from "./TranslationChallenge";
import { ProperNounGroups } from "./ProperNounGroups";
import { Ruby, TargetLanguageText } from "../../components/TargetLanguageText";

interface TranscriptionChallengeProps {
  challenge: TranscribeComprehensibleSentence;
  initialState?: TranscriptionState;
  initialInputs?: TranscriptionInput[];
  onComplete: (grade: PartGraded[], completedAtMs: number) => boolean;
  pendingReviewScope: string;
  keyboardTip: string | undefined;
  accessToken: string | undefined;
  onCantListen?: () => void;
  targetLanguage: Language;
  nativeLanguage: Language;
  autoplayed: boolean;
  setAutoplayed: () => void;
  deck: Deck;
  totalReviewsCompleted: bigint;
}

// Recursive reducer effects are not covered by React Compiler; compare every prop, including actions.
export const TranscriptionChallenge = memo(function TranscriptionChallenge({
  initialState,
  initialInputs,
  challenge,
  onComplete,
  keyboardTip,
  accessToken,
  onCantListen,
  targetLanguage,
  nativeLanguage,
  autoplayed,
  setAutoplayed,
  deck,
  totalReviewsCompleted,
  pendingReviewScope,
}: TranscriptionChallengeProps) {
  const [storage] = useState(() =>
    initialState
      ? undefined
      : new PendingReview<TranscriptionState>(
          transcription_pending_slot(
            challenge.parts,
            pendingReviewScope,
            get_app_version(),
            totalReviewsCompleted,
          ),
          (payload) =>
            transcription_resume(payload as TranscriptionState, challenge).state,
        ),
  );
  const [state, setState] = useState<TranscriptionState>(
    () =>
      initialState ??
      storage?.load() ??
      transcription_start(),
  );
  const stateRef = useRef(state);
  const view = useMemo(
    () => transcription_view(state, challenge, targetLanguage),
    [state, challenge, targetLanguage],
  );
  const editing = state.phase.type === "Editing";
  const verdict = view.verdict;
  const [audioError, setAudioError] = useState(false);

  const movieData = useMemo(() => deck.sentence_posters(
    challenge.movie_titles.map(([id]) => id), challenge.target_language,
  ), [deck, challenge.movie_titles, challenge.target_language]);
  const issueCopy = useMemo(() => report_issue_copy(), []);
  const gradingGenerationRef = useRef(0);
  const [showReportModal, setShowReportModal] = useState(false);
  const { bumpBackground } = useBackground();

  const wrongGramEntries = useMemo(() => {
    if (state.phase.type !== "Graded") return [];
    return get_transcription_review_definitions(
      challenge,
      state.phase.grade.results,
    );
  }, [state.phase, challenge]);

  const applyStep = useCallback(
    function apply(step: TranscriptionStep) {
      stateRef.current = step.state;
      setState(step.state);
      storage?.save(step.state);
      for (const effect of step.effects) {
        switch (effect.type) {
          case "Autograde": {
            bumpBackground(30.0);
            const generation = ++gradingGenerationRef.current;
            void autograde_transcription(
              effect.submission,
              accessToken,
              {
                targetLanguage,
                nativeLanguage,
              },
              challenge.movie_titles,
            ).then((grade) => {
              if (generation !== gradingGenerationRef.current) return;
              if (grade.autograding_error)
                reportAutogradeFailure(
                  "transcription",
                  grade.autograding_error,
                );
              apply(
                transcription_transition(
                  stateRef.current,
                  { type: "Graded", grade },
                  challenge,
                  targetLanguage,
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
            const accepted = onComplete(effect.results, effect.completed_at_ms);
            if (accepted) {
              storage?.clear();
              bumpBackground(30.0);
            }
            break;
          }
        }
      }
    },
    [
      storage,
      accessToken,
      bumpBackground,
      challenge,
      nativeLanguage,
      onComplete,
      targetLanguage,
    ],
  );
  const send = useCallback(
    (event: TranscriptionEvent) => {
      if (event.type === "CancelGrading") gradingGenerationRef.current++;
      applyStep(
        transcription_transition(
          stateRef.current, event, challenge, targetLanguage,
        ),
      );
    },
    [applyStep, challenge, targetLanguage],
  );

  // The host keys this component by challenge; resume only its initial snapshot.
  const resumeStep = useRef(() =>
    applyStep(transcription_resume(stateRef.current, challenge)),
  );
  useEffect(() => {
    const generation = gradingGenerationRef;
    resumeStep.current();
    return () => {
      generation.current++;
    };
  }, []);

  const content = (
    <div className="flex flex-col flex-1 justify-between">
      <div className="flex flex-1 flex-col gap-2">
        <ChallengeCard mode="review" className="p-5 relative gap-0">
          {challenge.second_chance && (
            <Badge className="absolute -top-2 -left-2 -rotate-12 z-10 shadow-sm text-sm">
              {t("translation-second-chance")}
            </Badge>
          )}
          <div className="space-y-6">
            {/* Audio + sentence with blanks, grouped so they read as one unit */}
            <div>
              <div className="flex flex-col items-center gap-2">
                <AudioButton
                  audioRequest={challenge.audio}
                  accessToken={accessToken}
                  autoPlay={true}
                  autoplayed={autoplayed}
                  setAutoplayed={setAutoplayed}
                  playPreAudio={true}
                  onError={() => setAudioError(true)}
                  onSuccess={() => setAudioError(false)}
                  visualizer
                />
                <TranscriptionInstructions mode="review" text={view.instructions} />
              </div>
              <div className="text-center pt-4">
                <div className="text-2xl font-semibold leading-relaxed">
                  <TranscriptionDraftBlanks />
                </div>
              </div>
            </div>

            {/* The clip sits under the answer area as secondary media.
                Watchable before grading — hearing the line is the exercise —
                but its caption elides the blanked words until grading, so
                the subtitle can't give the answer away. */}
            <VideoClipPlayer
              language={targetLanguage}
              text={challenge.target_language}
              accessToken={accessToken}
              deck={deck}
              maskedSentence={view.masked_sentence ?? undefined}
            />

            {editing && (
              <ProperNounGroups
                groups={view.proper_nouns}
                targetLanguage={targetLanguage}
              />
            )}

            {!editing && (
              <div className="space-y-5">
                <SentenceVerdict
                  grading={view.is_grading}
                  headline={verdict?.headline}
                  correctLabel={view.correct_label}
                  correct={
                    <TargetLanguageText language={targetLanguage}>
                      <Ruby segments={view.sentence_ruby}>
                        {challenge.target_language}
                      </Ruby>
                    </TargetLanguageText>
                  }
                  encouragement={verdict?.encouragement}
                  explanation={verdict?.explanation}
                  autogradingError={verdict?.autograding_error}
                  isPerfect={verdict?.perfect ?? false}
                  correctHasReadings={view.sentence_ruby.length > 0}
                  targetLanguage={targetLanguage}
                />

                {verdict && (
                  <>
                    {Array.isArray(verdict.compare) &&
                      verdict.compare.length > 0 &&
                      (() => {
                        const words = verdict.compare;

                        const ttsText = words.map((w) => `${w};`).join(" ");

                        return (
                          <div className="rounded-lg p-4 border">
                            <div className="flex flex-row items-center gap-3">
                              <p className="text-sm font-medium">
                                {verdict.compare_label}
                              </p>
                              <AudioButton
                                audioRequest={{
                                  request: {
                                    text: ttsText,
                                    language: targetLanguage,
                                    speed: 0.8,
                                  },
                                  provider: "Google",
                                }}
                                accessToken={accessToken}
                                size="icon"
                                variant="ghost"
                                temp
                              />
                              <div className="flex flex-row flex-wrap justify-around items-center gap-3">
                                {words.map((item, idx) => (
                                  <span key={idx} className="font-medium">
                                    <TargetLanguageText
                                      language={targetLanguage}
                                    >
                                      {item}
                                    </TargetLanguageText>
                                    {idx < words.length - 1 && ","}
                                  </span>
                                ))}
                              </div>
                            </div>
                          </div>
                        );
                      })()}

                    <div
                      className="rounded-lg p-4 border cursor-pointer select-none"
                      onClick={() => send({ type: "TranslationToggled" })}
                    >
                      <p className="text-sm font-medium mb-1">
                        {verdict.translation_label}
                      </p>
                      <p
                        className={`text-lg font-medium transition-all duration-100 ${
                          verdict.translation_revealed ? "" : "blur-sm"
                        }`}
                      >
                        {challenge.native_language}
                      </p>
                    </div>

                    <WordGrades
                      verdict={verdict}
                      gradeOptions={view.grade_options}
                      setGrade={(part_index, word_index, grade) =>
                        send({
                          type: "WordGradeChanged",
                          part_index,
                          word_index,
                          grade,
                        })
                      }
                      targetLanguage={targetLanguage}
                    />

                    {wrongGramEntries.length > 0 && (
                      <div className="space-y-2">
                        {wrongGramEntries.map((entry, i) => (
                          <GramDefinitionDisplay
                            key={i}
                            definition={entry.definition}
                            breakdown={entry.breakdown}
                            targetLanguage={targetLanguage}
                          />
                        ))}
                      </div>
                    )}
                  </>
                )}
              </div>
            )}
          </div>
        </ChallengeCard>

        {audioError && onCantListen && editing && (
          <AudioErrorBanner onSkip={onCantListen} />
        )}

        <TranscriptionDraftKeyboard />

        {/* Mobile keyboard tip - show on small screens when conditions are met */}
        {editing && keyboardTip && <MobileKeyboardTip tip={keyboardTip} />}

        {/* Movie posters - hidden after grading */}
        {editing && <MoviePosterGrid movieData={movieData} deck={deck} />}

        <ReportIssueLink
          label={issueCopy.menu_label}
          onClick={() => setShowReportModal(true)}
        />
      </div>

      <div className="mt-4 flex flex-col gap-2 sticky bottom-0">
        {onCantListen && editing && (
          <CantListenButton
            onClick={onCantListen}
            label={view.cant_listen_label}
          />
        )}

        <TranscriptionDraftSubmit />
      </div>

      <ReportIssueModal
        subject={{ Transcription: challenge }}
        open={showReportModal}
        onOpenChange={setShowReportModal}
        targetLanguage={targetLanguage}
      />
    </div>
  );
  return (
    <TranscriptionDraft
      state={state}
      initialInputs={initialInputs}
      challenge={challenge}
      view={view}
      targetLanguage={targetLanguage}
      send={send}
    >
      {content}
    </TranscriptionDraft>
  );
});

interface WordGradesProps {
  verdict: VerdictView;
  gradeOptions: GradeOptionView[];
  setGrade: (partIndex: number, wordIndex: number, grade: WordGrade) => void;
  targetLanguage: Language;
}

function WordGrades({
  verdict,
  gradeOptions,
  setGrade,
  targetLanguage,
}: WordGradesProps) {
  const [isOpen, setIsOpen] = useState(verdict.word_grades_open_by_default);
  if (verdict.word_grades.length === 0) return null;
  return (
    <Collapsible open={isOpen} onOpenChange={setIsOpen}>
      <CollapsibleTrigger asChild>
        <Button variant="ghost" className="w-full justify-between p-0">
          <span className="text-sm font-medium">
            {verdict.word_grades_title}
          </span>
          <span className="text-xs text-muted-foreground">
            {isOpen ? t("common-hide") : t("common-show")}
          </span>
        </Button>
      </CollapsibleTrigger>
      <CollapsibleContent>
        <div className="pt-3 space-y-3">
          <div className="text-sm text-muted-foreground">
            {verdict.submission_label}{" "}
            <TargetLanguageText language={targetLanguage}>
              {verdict.submission_text}
            </TargetLanguageText>
          </div>
          {verdict.word_grades.map((word) => (
            <div
              key={`${word.part_index}-${word.word_index}`}
              className="flex items-center gap-3 p-2 rounded-lg bg-muted/30"
            >
              <div className="flex-1 font-medium">
                <TargetLanguageText language={targetLanguage}>
                  {word.heard}
                </TargetLanguageText>
              </div>
              <Select
                value={String(word.selected)}
                onValueChange={(value) =>
                  setGrade(
                    word.part_index,
                    word.word_index,
                    gradeOptions[Number(value)].grade,
                  )
                }
              >
                <SelectTrigger className="w-[200px]">
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  {gradeOptions.map((option, index) => (
                    <SelectItem key={index} value={String(index)}>
                      {option.label}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
            </div>
          ))}
        </div>
      </CollapsibleContent>
    </Collapsible>
  );
}

// Static challenge/media children do not subscribe to keystrokes. The draft's
// three slots are the only context consumers, preserving the existing layout.
const TranscriptionDraftContext = createContext<{
  blanks: ReactNode;
  keyboard: ReactNode;
  submit: ReactNode;
} | null>(null);

/* eslint-disable react-hooks/preserve-manual-memoization -- The compiler cannot follow the ref callbacks stored in context slots; these explicit memos have complete dependencies. */
function TranscriptionDraft({ state, initialInputs, challenge, view, targetLanguage, send, children }: {
  state: TranscriptionState;
  initialInputs?: TranscriptionInput[];
  challenge: TranscribeComprehensibleSentence;
  view: ReturnType<typeof transcription_view>;
  targetLanguage: Language;
  send: (event: TranscriptionEvent) => void;
  children: ReactNode;
}) {
  "use no memo"; // Input refs and the three context slots are explicitly scoped here.
  const editing = state.phase.type === "Editing";
  const verdict = view.verdict;
  const [userInputs, setUserInputs] = useState(
    () => new Map(
      (state.phase.type === "Editing" ? initialInputs ?? [] : state.phase.submission)
        .map(({ index, text }) => [index, text]),
    ),
  );
  const [focusedInputIndex, setFocusedInputIndex] = useState<number | null>(
    null,
  );
  const [shiftHeld, setShiftHeld] = useState(false);
  const inputRefs = useRef<(HTMLTextAreaElement | null)[]>([]);
  // Find indices of words that should be blanks
  const blankIndices: number[] = useMemo(() => {
    const blankIndices: number[] = [];
    challenge.parts.forEach((item, index) => {
      if (item.type === "AskedToTranscribe") {
        blankIndices.push(index);
      }
    });
    return blankIndices;
  }, [challenge]);

  // Focus the first input on mount, and only on mount. `challenge` is a fresh
  // object every time the host recomputes its view (a clip landing, the
  // readiness tick), so depending on anything derived from it would steal the
  // caret back to the first blank mid-answer.
  const firstBlankIndexRef = useRef(blankIndices[0]);
  useEffect(() => {
    const firstBlankIndex = firstBlankIndexRef.current;
    if (firstBlankIndex === undefined) return;
    const timeout = setTimeout(() => {
      inputRefs.current[firstBlankIndex]?.focus();
    }, 100);
    return () => clearTimeout(timeout);
  }, []);

  // Track shift key state for uppercase accent keyboard
  useEffect(() => {
    const down = (e: KeyboardEvent) => {
      if (e.key === "Shift") setShiftHeld(true);
    };
    const up = (e: KeyboardEvent) => {
      if (e.key === "Shift") setShiftHeld(false);
    };
    window.addEventListener("keydown", down);
    window.addEventListener("keyup", up);
    return () => {
      window.removeEventListener("keydown", down);
      window.removeEventListener("keyup", up);
    };
  }, []);

  // Determine if accent keyboard should show uppercase
  const accentUppercase = useMemo(() => {
    if (shiftHeld) return true;
    // Uppercase when cursor is at position 0 of the first blank and it's the first part
    const firstBlank = blankIndices[0];
    if (firstBlank === undefined) return false;
    const activeIndex = focusedInputIndex ?? firstBlank;
    if (activeIndex !== firstBlank || firstBlank !== 0) return false;
    const value = userInputs.get(activeIndex) || "";
    // An empty input's cursor can only be at the start.
    return value === "";
  }, [shiftHeld, focusedInputIndex, blankIndices, userInputs]);

  const handleInputChange = (index: number, value: string) => {
    setUserInputs((inputs) => new Map(inputs).set(index, value));
  };

  const handleCharacterInsert = (char: string) => {
    // Use the last focused input index, or the first blank if none was focused
    const targetIndex =
      focusedInputIndex !== null ? focusedInputIndex : blankIndices[0];

    if (targetIndex !== undefined) {
      const currentValue = userInputs.get(targetIndex) || "";
      const input = inputRefs.current[targetIndex];

      if (input) {
        // Focus the input first to get correct selection
        input.focus();

        const start = input.selectionStart ?? currentValue.length;
        const end = input.selectionEnd ?? currentValue.length;
        const newValue =
          currentValue.substring(0, start) + char + currentValue.substring(end);

        handleInputChange(targetIndex, newValue);

        setTimeout(() => {
          if (input) {
            const newPosition = start + char.length;
            input.setSelectionRange(newPosition, newPosition);
            input.focus();
            setFocusedInputIndex(targetIndex);
          }
        }, 0);
      }
    }
  };

  const allBlanksFilledOut = transcription_can_submit(
    blankIndices.map((index) => userInputs.get(index) ?? ""),
  );
  const handleSubmit = useCallback(
    () => send({
      type: "Submit",
      inputs: blankIndices.map((index) => ({ index, text: userInputs.get(index) ?? "" })),
      now_ms: Date.now(),
    }),
    [send, blankIndices, userInputs],
  );
  const handleTranscriptionContinue = useCallback(
    () => send({ type: "Continue" }),
    [send],
  );

  // Global keyboard handler for Enter key
  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      const activeElement = document.activeElement;
      const isInputFocused =
        activeElement?.tagName === "INPUT" ||
        activeElement?.tagName === "TEXTAREA";

      if (e.key === "Enter") {
        if (isInputFocused) {
          e.preventDefault();

          // Find which input is focused
          const currentIndex = inputRefs.current.findIndex(
            (ref) => ref === activeElement,
          );
          if (currentIndex === -1) return;

          // Find next blank
          const currentBlankPosition = blankIndices.findIndex(
            (index) => index === currentIndex,
          );
          const nextBlankIndex = blankIndices[currentBlankPosition + 1];

          if (nextBlankIndex !== undefined) {
            // Focus next input
            inputRefs.current[nextBlankIndex]?.focus();
          } else if (editing && allBlanksFilledOut) {
            handleSubmit();
          }
        } else if (verdict) {
          e.preventDefault();
          handleTranscriptionContinue();
        }
      } else if (e.key === "ArrowRight" && verdict && !isInputFocused) {
        e.preventDefault();
        handleTranscriptionContinue();
      }
    };

    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [
    verdict,
    editing,
    handleTranscriptionContinue,
    blankIndices,
    allBlanksFilledOut,
    handleSubmit,
  ]);

  const renderSentenceWithBlanks = () => {
    const askedToTranscribeParts = challenge.parts.filter(
      (part) => part.type === "AskedToTranscribe",
    );
    const isSinglePartTranscription =
      askedToTranscribeParts.length === 1 &&
      challenge.parts.every(
        (part) =>
          part.type === "AskedToTranscribe" ||
          (part.type === "Provided" &&
            part.part.word.word_type?.type !== "Heteronym"),
      );

    return (
      <SentenceChunks chunks={view.chunks}>
        {(index, last) => {
          const item = challenge.parts[index];
          if (item.type === "AskedToTranscribe") {
            if (item.parts.length === 0) {
              throw new Error("AskedToTranscribe part has no parts");
            }
            const end_whitespace = item.parts[item.parts.length - 1].whitespace;
            const blank = view.blanks.find((blank) => blank.index === index)!;

            return (
              <span key={index} className="min-w-0">
                <InlineTextarea
                  ref={(el) => {
                    inputRefs.current[index] = el;
                  }}
                  value={editing ? userInputs.get(index) ?? "" : blank.text ?? ""}
                  onChange={(e) => handleInputChange(index, e.target.value)}
                  onFocus={() => setFocusedInputIndex(index)}
                  onBlur={() => {
                    // Keep track of last focused input but allow blur
                    // The accent keyboard will refocus when clicked
                  }}
                  disabled={!blank.editable}
                  lang={languageToLangAttr(targetLanguage)}
                  autoCorrect="off"
                  autoCapitalize={index === 0 ? "sentences" : "off"}
                  spellCheck={false}
                  className={`inline-block max-w-full ${
                    isSinglePartTranscription ? "min-w-64" : "min-w-32"
                  } mx-1 text-center resize-none text-l font-semibold ${getInputClassName(
                    index,
                  )} border-0 border-b-3 border-dotted`}
                  placeholder={view.placeholder}
                />
                <span>{!last && end_whitespace}</span>
              </span>
            );
          } else {
            return (
              <span key={index}>
                <TargetLanguageText language={targetLanguage}>
                  {item.part.word.text}
                </TargetLanguageText>
                {!last && item.part.whitespace}
              </span>
            );
          }
        }}
      </SentenceChunks>
    );
  };

  const getInputClassName = (index: number) =>
    ({
      Neutral: "border-muted-foreground/30",
      Perfect: "border-positive bg-positive-field",
      Typo: "border-caution bg-caution-field",
      PhoneticallyIdentical: "border-caution bg-caution-field",
      PhoneticallySimilar: "border-warning bg-warning-field",
      Wrong: "border-negative bg-negative-field",
    })[view.blanks.find((blank) => blank.index === index)!.tint];

  return <TranscriptionDraftContext.Provider value={{
    blanks: renderSentenceWithBlanks(),
    keyboard: <>
        {/* Accented character keyboard - show when not graded, language supports it, and not on small screens */}
        {editing &&
          (targetLanguage === "French" ||
            targetLanguage === "SpanishLatinAmerican" ||
            targetLanguage === "SpanishPeninsular" ||
            targetLanguage === "German") && (
            <AccentedCharacterKeyboard
              onCharacterInsert={handleCharacterInsert}
              language={targetLanguage}
              uppercase={accentUppercase}
              className="hidden md:flex mt-3 p-3 border rounded-lg bg-muted/30"
            />
          )}

    </>,
    submit: (
        <div>
          {view.is_grading ? (
            <div className="flex gap-2">
              <Button className="flex-1 h-14 text-lg" size="lg" disabled>
                {t("common-grading")}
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
              onClick={verdict ? handleTranscriptionContinue : handleSubmit}
              disabled={editing ? !allBlanksFilledOut : !view.can_continue}
              className="w-full h-14 text-lg"
              size="lg"
            >
              {editing ? (
                <span className="relative flex items-center justify-center">
                  {view.submit_label}
                  <span className="absolute left-full ml-2 text-sm text-muted-foreground hide-keyboard-hint-mobile">
                    (⏎)
                  </span>
                </span>
              ) : (
                <span className="relative flex items-center justify-center">
                  {verdict?.continue_label}
                  <span className="absolute left-full ml-2 text-sm text-muted-foreground hide-keyboard-hint-mobile">
                    (⏎)
                  </span>
                </span>
              )}
            </Button>
          )}
        </div>
    ),
  }}>{children}</TranscriptionDraftContext.Provider>;
}

/* eslint-enable react-hooks/preserve-manual-memoization */
function TranscriptionDraftBlanks() {
  return useContext(TranscriptionDraftContext)!.blanks;
}
function TranscriptionDraftKeyboard() {
  return useContext(TranscriptionDraftContext)!.keyboard;
}
function TranscriptionDraftSubmit() {
  return useContext(TranscriptionDraftContext)!.submit;
}

export function TranscriptionInstructions({
  mode,
  text,
}: {
  mode: "preview" | "review";
  text: string;
}) {
  return (
    <p className={mode === "preview" ? "text-4xl font-bold break-words" : "text-sm text-muted-foreground"}>
      {text}
    </p>
  );
}
