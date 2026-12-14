import { t } from "@/lib/i18n";
import * as Sentry from "@sentry/react";
import { useState, useEffect } from "react";
import { motion, AnimatePresence } from "framer-motion";
import { Button } from "@/components/ui/button";
import "./CoursePicker.css";
import { ArrowRight, Check, ChevronsUpDown } from "lucide-react";
import {
  OnboardingFlow,
  type OnboardingSelections,
  type HeardAbout,
} from "@/onboarding/OnboardingFlow";
import {
  Command,
  CommandEmpty,
  CommandGroup,
  CommandInput,
  CommandItem,
  CommandList,
} from "@/components/ui/command";
import {
  Popover,
  PopoverContent,
  PopoverTrigger,
} from "@/components/ui/popover";
import { cn, nativeLanguageNames } from "@/lib/utils";
import { LanguageIcon } from "@/components/LanguageIcon";
import { LANGUAGES, detectBrowserLanguage } from "@/lib/languages";
import type {
  Language,
  OnboardingPurpose,
} from "../../../yap-frontend-rs/pkg/yap_frontend_rs";
import { useWeapon } from "@/core/weapon";
import {
  get_available_courses,
  get_language_name,
} from "../../../yap-frontend-rs/pkg/yap_frontend_rs";
import { TopPageLayout } from "@/components/TopPageLayout";
import type { UserInfo } from "@/app/context";

type LanguageSelectionState =
  | { stage: "selectingNative" }
  | { stage: "selectingTarget"; nativeLanguage: Language }
  | { stage: "onboarding"; nativeLanguage: Language; targetLanguage: Language };

interface CoursePickerProps {
  onLanguagesConfirmed: (native: Language, target: Language) => void;
  onOnboardingComplete: (
    selections: OnboardingSelections,
    target: Language,
  ) => void;
  onHeardAbout: (value: HeardAbout) => void;
  hasHeardAbout: boolean;
  onboardedLanguages: Language[];
  currentTargetLanguage?: Language;
  showResumeButton?: boolean;
  onResume?: () => void;
  userInfo?: UserInfo;
  onBack?: () => void;
  purpose?: OnboardingPurpose;
}

export function CoursePicker({
  onLanguagesConfirmed,
  onOnboardingComplete,
  onHeardAbout,
  hasHeardAbout,
  onboardedLanguages,
  currentTargetLanguage,
  showResumeButton,
  onResume,
  userInfo,
  onBack,
  purpose = "App",
}: CoursePickerProps) {
  const [availableCourses] = useState(get_available_courses);
  const nativeLanguages = [
    ...new Set(availableCourses.map((course) => course.nativeLanguage)),
  ];
  const [selectionState, setSelectionState] = useState<LanguageSelectionState>(() => {
    const nativeLanguage = detectBrowserLanguage();
    return nativeLanguage && nativeLanguages.includes(nativeLanguage)
      ? { stage: "selectingTarget", nativeLanguage }
      : { stage: "selectingNative" };
  });
  const [comboboxOpen, setComboboxOpen] = useState(false);
  const weapon = useWeapon();

  const handleTargetLanguageSelected = (
    nativeLanguage: Language,
    lang: Language,
  ) => {
    if (onboardedLanguages.includes(lang)) {
      onLanguagesConfirmed(nativeLanguage, lang);
    } else {
      setSelectionState({
        stage: "onboarding",
        nativeLanguage,
        targetLanguage: lang,
      });
    }
  };

  const targetLanguages =
    selectionState.stage === "selectingNative"
      ? []
      : availableCourses
          .filter(
            (course) => course.nativeLanguage === selectionState.nativeLanguage,
          )
          .map((course) => course.targetLanguage);

  useEffect(() => {
    if (selectionState.stage === "onboarding") {
      Sentry.addBreadcrumb({
        category: "language-pack",
        message: `Caching ${selectionState.nativeLanguage} → ${selectionState.targetLanguage}`,
        level: "info",
      });
      weapon
        .cache_language_pack({
          nativeLanguage: selectionState.nativeLanguage,
          targetLanguage: selectionState.targetLanguage,
        })
        .catch((e: unknown) => {
          Sentry.captureException(e);
        });
    }
  }, [selectionState, weapon]);

  const yaptownTitle =
    selectionState.stage === "onboarding"
      ? LANGUAGES[selectionState.targetLanguage].yaptownName
      : "Yap.Town";

  return (
    <TopPageLayout
      userInfo={userInfo}
      headerProps={{
        showSignupNag: false,
        title: yaptownTitle,
        backButton: onBack ? { label: yaptownTitle, onBack } : undefined,
      }}
    >
      {/* Main content */}
      <div className="relative z-10 flex items-center justify-center">
        <AnimatePresence mode="wait">
          {selectionState.stage === "selectingNative" ? (
            <motion.div
              key="native-selection"
              initial={{ opacity: 0, y: 20 }}
              animate={{ opacity: 1, y: 0 }}
              exit={{ opacity: 0, y: -20 }}
              className="course-picker"
            >
              <div className="flex flex-col gap-3 text-center">
                <h1>{t("course-picker-what-s-your-native-language")}</h1>
                <p>{t("course-picker-so-we-can-talk-to-you")}</p>
              </div>

              <div className="course-options">
                {nativeLanguages.map((lang) => (
                  <LanguageTile
                    key={lang}
                    language={lang}
                    name={LANGUAGES[lang].iSpeak}
                    variant={nativeLanguageNames[lang]}
                    onClick={() => {
                      setSelectionState({
                        stage: "selectingTarget",
                        nativeLanguage: lang,
                      });
                    }}
                  />
                ))}
              </div>
            </motion.div>
          ) : selectionState.stage === "selectingTarget" ? (
            <div
              key="target-selection"
              className="course-picker"
            >
              <h1>
                {purpose === "AnkiDeck"
                  ? t("course-picker-what-language-would-you-like-an-anki-deck-for")
                  : t("course-picker-view-what-language-will-you-speak-next")}
              </h1>

              {/* Native language selector */}
              <div className="flex flex-wrap items-center justify-center gap-2">
                <span className="text-sm font-semibold">
                  {t("course-picker-native-language")}
                </span>
                <Popover open={comboboxOpen} onOpenChange={setComboboxOpen}>
                  <PopoverTrigger asChild>
                    <Button
                      variant="outline"
                      role="combobox"
                      aria-label={t("course-picker-native-language")}
                      aria-expanded={comboboxOpen}
                      className="rounded-full bg-card/70 px-4 gap-2"
                    >
                      <>
                        <LanguageIcon
                          icon={LANGUAGES[selectionState.nativeLanguage].icon}
                          className="size-6"
                        />
                        {nativeLanguageNames[selectionState.nativeLanguage]}
                      </>
                      <ChevronsUpDown className="ml-2 h-4 w-4 shrink-0 opacity-50" />
                    </Button>
                  </PopoverTrigger>
                  <PopoverContent className="w-56 p-0">
                    <Command>
                      <CommandInput
                        placeholder={t("course-picker-search-language")}
                      />
                      <CommandList>
                        <CommandEmpty>
                          {t("course-picker-no-language-found")}
                        </CommandEmpty>
                        <CommandGroup>
                          {nativeLanguages.map((lang) => (
                            <CommandItem
                              key={lang}
                              value={nativeLanguageNames[lang]}
                              onSelect={() => {
                                setSelectionState({
                                  stage: "selectingTarget",
                                  nativeLanguage: lang,
                                });
                                setComboboxOpen(false);
                              }}
                            >
                              <Check
                                className={cn(
                                  "mr-2 h-4 w-4",
                                  selectionState.nativeLanguage === lang
                                    ? "opacity-100"
                                    : "opacity-0",
                                )}
                              />
                              <LanguageIcon
                                icon={LANGUAGES[lang].icon}
                                className="size-6"
                              />
                              {nativeLanguageNames[lang]}
                            </CommandItem>
                          ))}
                        </CommandGroup>
                      </CommandList>
                    </Command>
                  </PopoverContent>
                </Popover>
              </div>

              {showResumeButton && currentTargetLanguage && onResume && (
                <>
                  <button
                    type="button"
                    className="course-option flex w-full max-w-lg items-center gap-4 p-5"
                    onClick={onResume}
                  >
                    <LanguageIcon
                      icon={LANGUAGES[currentTargetLanguage].icon}
                      className="size-14"
                    />
                    <span className="text-left">
                      <span className="block text-xl font-bold">
                        {t("onboarding-resume-course", {
                          language: String(
                            get_language_name(currentTargetLanguage).full,
                          ),
                        })}
                      </span>
                      <span className="text-sm text-muted-foreground">
                        {t("course-picker-continue-where-you-left-off")}
                      </span>
                    </span>
                    <ArrowRight className="h-6 w-6 ml-auto" />
                  </button>
                  <SectionDivider
                    label={t("course-picker-or-choose-a-different-language")}
                  />
                </>
              )}

              {(
                [
                  ["stable", null],
                  ["beta", t("course-picker-beta-languages")],
                  ["alpha", t("course-picker-alpha-languages")],
                ] as const
              ).map(([status, label]) => {
                const languages = targetLanguages.filter(
                  (lang) => LANGUAGES[lang].status === status,
                );
                if (languages.length === 0) return null;
                return (
                  <section key={status} className="flex w-full flex-col gap-4">
                    {label && <SectionDivider label={label} />}
                    <div className="course-options">
                      {languages.map((lang) => (
                        <LanguageTile
                          key={lang}
                          language={lang}
                          {...get_language_name(lang)}
                          onClick={() =>
                            handleTargetLanguageSelected(
                              selectionState.nativeLanguage,
                              lang,
                            )
                          }
                        />
                      ))}
                    </div>
                  </section>
                );
              })}

              <p className="text-center text-sm text-balance">
                {t("course-picker-yap-town-is-great-for-beginner-and-intermediate-students")}
              </p>
            </div>
          ) : selectionState.stage === "onboarding" ? (
            <OnboardingFlow
              purpose={purpose}
              targetLanguage={selectionState.targetLanguage}
              nativeLanguage={selectionState.nativeLanguage}
              hasHeardAbout={hasHeardAbout}
              onHeardAbout={onHeardAbout}
              onComplete={(selections) => {
                onOnboardingComplete(selections, selectionState.targetLanguage);
                onLanguagesConfirmed(
                  selectionState.nativeLanguage,
                  selectionState.targetLanguage,
                );
              }}
              onBack={() => {
                setSelectionState({
                  stage: "selectingTarget",
                  nativeLanguage: selectionState.nativeLanguage,
                });
              }}
            />
          ) : null}
        </AnimatePresence>
      </div>
    </TopPageLayout>
  );
}

function LanguageTile({
  language,
  name,
  variant,
  onClick,
}: {
  language: Language;
  name: string;
  variant?: string | null;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      className="course-option group flex flex-col items-center gap-2 px-2 py-4 text-center md:py-5"
      onClick={onClick}
    >
      <LanguageIcon
        icon={LANGUAGES[language].icon}
        className="size-20 motion-safe:transition-transform motion-safe:group-hover:-rotate-6 sm:size-24 lg:size-28"
      />
      <span className="flex min-h-11 flex-col justify-center gap-0.5">
        <span className="font-heading text-lg leading-tight font-extrabold md:text-xl">
          {name}
        </span>
        {variant && <span className="text-sm leading-tight opacity-80">{variant}</span>}
      </span>
    </button>
  );
}

function SectionDivider({ label }: { label: string }) {
  return (
    <h2 className="flex w-full items-center gap-4 text-xs font-bold tracking-widest uppercase">
      <span className="flex-1 border-t border-current/25" />
      {label}
      <span className="flex-1 border-t border-current/25" />
    </h2>
  );
}
