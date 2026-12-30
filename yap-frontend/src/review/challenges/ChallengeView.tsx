import type { ComponentProps } from "react";
import {
  type ChallengeDraft,
  type ChallengeView as Prompt,
  type HomeScreenView,
  type Language,
  translation_start,
  translation_view,
  flashcard_view,
  pronunciation_view,
} from "../../../../yap-frontend-rs/pkg";
import { TargetLanguageText } from "@/components/TargetLanguageText";
import { ChallengeCard } from "./ChallengeCard";
import { ChallengeSentence } from "./translation-verdict";
import { FlashcardChallenge, FlashcardFront } from "./FlashcardChallenge";
import { useCardPictures } from "./useCardPictures";
import {
  PronunciationChallenge,
  PronunciationPattern,
} from "./PronunciationChallenge";
import { TranslationChallenge } from "./TranslationChallenge";
import {
  TranscriptionChallenge,
  TranscriptionInstructions,
} from "./TranscriptionChallenge";

function pronunciationView(
  challenge: Extract<Prompt["challenge"], { type: "PronunciationChallenge" }>,
  language: Language,
) {
  return pronunciation_view(
    challenge.pattern,
    challenge.guide,
    challenge.cues,
    challenge.is_new,
    challenge.times_type_seen,
    language,
  );
}

type PreviewProps = {
  home: HomeScreenView;
  // Captured Home fixtures contain only the projected headline.
  prompt?: Prompt;
};

export function ChallengePreview({ home, prompt }: PreviewProps) {
  return (
    <ChallengeCard mode="preview" upNext={home.up_next}>
      <PreviewPrompt home={home} prompt={prompt} />
    </ChallengeCard>
  );
}

function PreviewPrompt({ home, prompt }: PreviewProps) {
  const { up_next: upNext, target_language: targetLanguage } = home;
  const challenge = prompt?.challenge;
  switch (challenge?.type) {
    case "TranslateComprehensibleSentence": {
      const view = translation_view(prompt?.translation ?? translation_start(), challenge, {
        targetLanguage,
        nativeLanguage: home.native_language,
      });
      return (
        <ChallengeSentence
          words={view.words}
          chunks={view.chunks}
          targetLanguage={targetLanguage}
        />
      );
    }
    case "PronunciationChallenge":
      return (
        <PronunciationPattern
          view={pronunciationView(challenge, targetLanguage)}
          targetLanguage={targetLanguage}
        />
      );
    case "FlashCardReview":
      if (upNext.kind === "Flashcard" && challenge.flashcard.content.type === "Gram") {
        return (
          <FlashcardFront content={challenge.flashcard.content} targetLanguage={targetLanguage} />
        );
      }
      break;
    case "TranscribeComprehensibleSentence":
      return <TranscriptionInstructions mode="preview" text={upNext.headline} />;
  }
  // Listening prompts must never expose the answer on Home.
  return (
    <p className="text-4xl font-bold break-words">
      <TargetLanguageText language={targetLanguage}>{upNext.headline}</TargetLanguageText>
    </p>
  );
}

type Props = Omit<
  ComponentProps<typeof TranscriptionChallenge>,
  "challenge" | "onComplete" | "initialInputs"
> & {
  challenge: Prompt["challenge"];
  onRating: NonNullable<ComponentProps<typeof FlashcardChallenge>["onRating"]>;
  onCantSpeak: () => void;
  totalCount: number;
  onTranslationComplete: ComponentProps<
    typeof TranslationChallenge
  >["onComplete"];
  onTranscriptionComplete: ComponentProps<
    typeof TranscriptionChallenge
  >["onComplete"];
  reportIssue?: { label: string; onClick: () => void };
  draft?: ChallengeDraft;
  translationState?: ComponentProps<typeof TranslationChallenge>["initialState"];
};

export function ChallengeView({
  challenge: currentChallenge,
  onRating,
  accessToken,
  onCantSpeak,
  onCantListen,
  targetLanguage,
  nativeLanguage,
  totalReviewsCompleted,
  totalCount,
  keyboardTip,
  autoplayed,
  setAutoplayed,
  onTranslationComplete,
  onTranscriptionComplete,
  deck,
  reportIssue,
  initialState,
  draft,
  translationState,
  pendingReviewScope,
}: Props) {
  const pictures = useCardPictures(
    currentChallenge.type === "FlashCardReview" ? currentChallenge.flashcard.content : undefined,
    targetLanguage,
    nativeLanguage,
  );
  return currentChallenge.type === "PronunciationChallenge" ? (
    <PronunciationChallenge
      view={pronunciationView(currentChallenge, targetLanguage)}
      onRating={onRating}
      accessToken={accessToken}
      onCantSpeak={onCantSpeak}
      targetLanguage={targetLanguage}
      nativeLanguage={nativeLanguage}
      key={totalReviewsCompleted}
    />
  ) : currentChallenge.type === "FlashCardReview" ? (
    <FlashcardChallenge
      audioRequest={currentChallenge.flashcard.audio}
      content={currentChallenge.flashcard.content}
      pictures={pictures}
      view={flashcard_view(
        currentChallenge.flashcard,
        currentChallenge.is_new,
        totalCount,
        currentChallenge.times_type_seen,
        targetLanguage,
        nativeLanguage,
      )}
      onRating={onRating}
      accessToken={accessToken}
      key={totalReviewsCompleted}
      onCantListen={onCantListen}
      targetLanguage={targetLanguage}
      autoplayed={autoplayed}
      setAutoplayed={setAutoplayed}
      reportIssue={reportIssue}
    />
  ) : currentChallenge.type === "TranslateComprehensibleSentence" ? (
    <TranslationChallenge
      initialState={translationState}
      initialText={draft?.type === "Translation" ? draft.text : undefined}
      sentence={currentChallenge}
      onComplete={onTranslationComplete}
      accessToken={accessToken}
      key={`${totalReviewsCompleted}:${currentChallenge.target_language}`}
      targetLanguage={targetLanguage}
      nativeLanguage={nativeLanguage}
      autoplayed={autoplayed}
      setAutoplayed={setAutoplayed}
      deck={deck}
      pendingReviewScope={pendingReviewScope}
      totalReviewsCompleted={totalReviewsCompleted}
    />
  ) : (
    <TranscriptionChallenge
      initialState={initialState}
      initialInputs={draft?.type === "Transcription" ? draft.inputs : undefined}
      challenge={currentChallenge}
      onComplete={onTranscriptionComplete}
      keyboardTip={keyboardTip}
      accessToken={accessToken}
      key={`${totalReviewsCompleted}:${currentChallenge.target_language}`}
      onCantListen={onCantListen}
      targetLanguage={targetLanguage}
      nativeLanguage={nativeLanguage}
      autoplayed={autoplayed}
      setAutoplayed={setAutoplayed}
      deck={deck}
      pendingReviewScope={pendingReviewScope}
      totalReviewsCompleted={totalReviewsCompleted}
    />
  );
}
