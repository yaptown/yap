import { t } from "@/lib/i18n";
import { account_copy } from "../../../yap-frontend-rs/pkg";
import { useCallback, useEffect, useRef, useState } from "react";
import { Link } from "react-router-dom";
import { supabase } from "@/lib/supabase";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { Label } from "@/components/ui/label";
import { Input } from "@/components/ui/input";
import { Button } from "@/components/ui/button";
import {
  armConditional,
  browserSupportsWebAuthn,
  canAutofillPasskey,
  canCreatePasskey,
  disarm,
  isCancelled,
  registerPasskeyCeremony,
  signInWithPasskeyModal,
} from "@/auth/passkey";
import { ArrowRight, KeyRound } from "lucide-react";
import balloon from "@/assets/balloon.svg";
import type { Session } from "@supabase/supabase-js";

interface AuthDialogProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  view: "signin" | "signup";
  onViewChange: (view: "signin" | "signup") => void;
}

const PASSKEY_OFFER_DISMISSED_KEY = "yap-passkey-offer-dismissed";

/** Fixed strings only — raw WebAuthn error messages can name authenticator
 * hardware, and Sentry replay records rendered text verbatim. */
const PASSKEY_SIGNIN_FAILED = t(
  "auth-dialog-couldn-t-sign-in-with-a-passkey-try-your",
);
const PASSKEY_SETUP_FAILED = t(
  "passkey-settings-couldn-t-set-up-a-passkey-on-this-device",
);

/**
 * After a password sign-in, decide whether to show the "skip the password
 * next time?" offer. Gates ordered cheapest-first so the common case adds
 * nothing to the sign-in path; passkey.list() is raced against a timer so
 * a slow network can't hold the dialog hostage.
 */
async function shouldOfferPasskey(session: Session): Promise<boolean> {
  if (localStorage.getItem(PASSKEY_OFFER_DISMISSED_KEY) === "true")
    return false;
  if (!session.user.email_confirmed_at) return false;
  if (!(await canCreatePasskey())) return false;
  try {
    const existing = await Promise.race([
      supabase.auth.passkey.list().then(({ data }) => data),
      new Promise<null>((resolve) => setTimeout(() => resolve(null), 800)),
    ]);
    // null = errored or too slow: skip the offer rather than stall.
    return existing !== null && existing.length === 0;
  } catch {
    return false;
  }
}

export function AuthDialog({
  open,
  onOpenChange,
  view,
  onViewChange,
}: AuthDialogProps) {
  const copy = account_copy();
  const [loading, setLoading] = useState(false);
  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [passkeyOffer, setPasskeyOffer] = useState(false);
  const signinEmailRef = useRef<HTMLInputElement>(null);

  // Android can shrink only the visual viewport when the keyboard opens.
  // Fixed positioning and dvh still refer to the taller layout viewport.
  const [viewport, setViewport] = useState<{ top: number; height: number }>();
  useEffect(() => {
    const visible = window.visualViewport;
    if (!open || !visible) return;
    const update = () => {
      if (visible.scale !== 1) return;
      setViewport({ top: visible.offsetTop, height: visible.height });
    };
    update();
    visible.addEventListener("resize", update);
    visible.addEventListener("scroll", update);
    return () => {
      visible.removeEventListener("resize", update);
      visible.removeEventListener("scroll", update);
    };
  }, [open]);
  const compact = viewport && viewport.height < 580;

  // The dialog outlives sign-ins now (it's mounted in a provider, not in
  // Header's signed-out branch), so clear everything on close — the
  // password must not sit in React state indefinitely. Every close path,
  // including Escape, funnels through Radix's onOpenChange.
  const handleOpenChange = useCallback(
    (next: boolean) => {
      if (!next) {
        setEmail("");
        setPassword("");
        setError(null);
        setPasskeyOffer(false);
        setLoading(false);
      }
      onOpenChange(next);
    },
    [onOpenChange],
  );

  // Arm the conditional (autofill) passkey request while the sign-in form
  // is showing. The browser surfaces the passkey in the email field's
  // autofill dropdown / QuickType bar; picking it resolves with a session.
  useEffect(() => {
    if (!open || view !== "signin") return;
    let cancelled = false;
    (async () => {
      if (!(await canAutofillPasskey()) || cancelled) return;
      const session = await armConditional();
      if (session && !cancelled) {
        handleOpenChange(false);
      }
    })().catch(() => {
      // Conditional flow is invisible until it succeeds — failures stay
      // silent (the user can always sign in normally).
    });
    return () => {
      cancelled = true;
      disarm();
    };
  }, [open, view, handleOpenChange]);

  const finishSignIn = async (session: Session | null) => {
    if (session && (await shouldOfferPasskey(session))) {
      setPasskeyOffer(true);
    } else {
      handleOpenChange(false);
    }
  };

  const handleSignUp = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);
    setLoading(true);

    const { data, error } = await supabase.auth.signUp({
      email,
      password,
    });

    if (error) {
      setError(error.message);
    } else if (data.user) {
      const { error: signInError } = await supabase.auth.signInWithPassword({
        email,
        password,
      });

      if (signInError) {
        setError(signInError.message);
      } else {
        // No passkey offer here: the email is unconfirmed, so
        // registration would be rejected. The confirm-email page owns
        // the new-user offer.
        handleOpenChange(false);
      }
    }
    setLoading(false);
  };

  const handlePasskeySignIn = async () => {
    setError(null);
    setLoading(true);
    try {
      const session = await signInWithPasskeyModal();
      if (session) {
        handleOpenChange(false);
      }
    } catch (err) {
      if (!isCancelled(err)) {
        setError(PASSKEY_SIGNIN_FAILED);
      }
    }
    setLoading(false);
  };

  const handleSignIn = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);
    setLoading(true);

    const { data, error } = await supabase.auth.signInWithPassword({
      email,
      password,
    });

    if (error) {
      setError(error.message);
    } else {
      await finishSignIn(data.session);
    }
    setLoading(false);
  };

  const handleCreatePasskey = async () => {
    setError(null);
    setLoading(true);
    try {
      await registerPasskeyCeremony();
      handleOpenChange(false);
    } catch (err) {
      if (isCancelled(err)) {
        // They changed their mind at the system sheet; treat as "not now"
        // without burning a dismissal.
        handleOpenChange(false);
      } else {
        setError(PASSKEY_SETUP_FAILED);
      }
    }
    setLoading(false);
  };

  const handleDeclinePasskey = () => {
    localStorage.setItem(PASSKEY_OFFER_DISMISSED_KEY, "true");
    handleOpenChange(false);
  };

  return (
    <Dialog open={open} onOpenChange={handleOpenChange}>
      <DialogContent
        style={
          viewport && {
            top: viewport.top + viewport.height / 2,
            maxHeight: viewport.height - 24,
          }
        }
        data-compact={compact || undefined}
        className="max-h-[calc(100dvh-2rem)] auto-rows-max gap-5 overflow-y-auto data-[compact]:gap-3 data-[compact]:p-4 overscroll-contain rounded-3xl p-5 sm:max-w-md sm:p-7 [&_[data-slot=common-close]]:top-3 [&_[data-slot=common-close]]:right-3 [&_[data-slot=common-close]]:p-2"
        onPointerDownOutside={(e) => e.preventDefault()}
        onInteractOutside={(e) => e.preventDefault()}
        onOpenAutoFocus={(e) => {
          // Radix focuses the dialog content itself; the autofill dropdown
          // only appears once the email input has focus, so put it there.
          if (view === "signin" && !passkeyOffer) {
            e.preventDefault();
            signinEmailRef.current?.focus();
          }
        }}
      >
        {passkeyOffer ? (
          <>
            <DialogHeader className="items-center sm:text-center">
              <KeyRound aria-hidden className="size-9 text-primary" />
              <DialogTitle className="text-2xl font-extrabold text-balance">
                {t("auth-dialog-skip-the-password-next-time")}
              </DialogTitle>
              <DialogDescription className="text-balance">
                {t("auth-dialog-set-up-a-passkey-to-sign-in-with-your")}
              </DialogDescription>
            </DialogHeader>
            <div className="flex flex-col gap-2">
              {error && (
                <p role="alert" className="text-sm text-negative">
                  {error}
                </p>
              )}
              <Button
                className="h-11"
                disabled={loading}
                onClick={handleCreatePasskey}
              >
                {loading
                  ? t("auth-dialog-working")
                  : t("auth-dialog-set-up-a-passkey")}
              </Button>
              <Button
                variant="ghost"
                disabled={loading}
                onClick={handleDeclinePasskey}
              >
                {t("common-not-now")}
              </Button>
            </div>
          </>
        ) : (
          <>
            <DialogHeader
              className={
                compact ? "px-8 text-center" : "items-center sm:text-center"
              }
            >
              <img
                src={balloon}
                alt=""
                width={136}
                height={83}
                className={
                  compact
                    ? "hidden"
                    : "h-20 w-auto [@media(max-height:700px)]:h-12"
                }
              />
              <DialogTitle
                className={
                  compact
                    ? "text-lg font-black"
                    : "text-[clamp(1.35rem,6vw,1.8rem)] leading-tight font-black tracking-tight text-balance"
                }
              >
                {copy.dialog_title}
              </DialogTitle>
              <DialogDescription
                className={compact ? "sr-only" : "max-w-xs text-balance"}
              >
                {copy.dialog_description}
              </DialogDescription>
            </DialogHeader>
            <Tabs
              value={view}
              onValueChange={(v) => onViewChange(v as "signin" | "signup")}
              className={compact ? "min-w-0 gap-3" : "min-w-0 gap-5"}
            >
              <TabsList className="grid h-11 w-full grid-cols-2 rounded-xl p-1">
                <TabsTrigger className="rounded-lg font-bold" value="signin">
                  {copy.sign_in_tab}
                </TabsTrigger>
                <TabsTrigger className="rounded-lg font-bold" value="signup">
                  {copy.sign_up_tab}
                </TabsTrigger>
              </TabsList>
              {(["signin", "signup"] as const).map((mode) => {
                const signingIn = mode === "signin";
                const submitLabel = signingIn
                  ? copy.sign_in_button
                  : copy.sign_up_button;
                const pendingLabel = signingIn
                  ? copy.signing_in_button
                  : copy.signing_up_button;
                return (
                  <TabsContent key={mode} value={mode}>
                    <form
                      onSubmit={signingIn ? handleSignIn : handleSignUp}
                      className="flex flex-col gap-4"
                    >
                      <div className="flex flex-col gap-2">
                        <Label htmlFor={`${mode}-email`}>
                          {copy.email_label}
                        </Label>
                        <Input
                          id={`${mode}-email`}
                          type="email"
                          className="h-11 rounded-xl"
                          ref={signingIn ? signinEmailRef : undefined}
                          autoComplete={
                            signingIn ? "username webauthn" : "email"
                          }
                          value={email}
                          onChange={(e) => setEmail(e.target.value)}
                          required
                          disabled={loading}
                        />
                      </div>
                      <div className="flex flex-col gap-2">
                        <div className="flex flex-wrap items-baseline justify-between gap-x-2 gap-y-1">
                          <Label htmlFor={`${mode}-password`}>
                            {copy.password_label}
                          </Label>
                          {signingIn && (
                            <Link
                              to="/forgot-password"
                              onClick={() => handleOpenChange(false)}
                              className="text-sm font-medium text-muted-foreground underline underline-offset-4 hover:text-foreground"
                            >
                              {copy.forgot_password}
                            </Link>
                          )}
                        </div>
                        <Input
                          id={`${mode}-password`}
                          type="password"
                          className="h-11 rounded-xl"
                          autoComplete={
                            signingIn ? "current-password" : "new-password"
                          }
                          value={password}
                          onChange={(e) => setPassword(e.target.value)}
                          required
                          disabled={loading}
                        />
                      </div>
                      {error && (
                        <p role="alert" className="text-sm text-negative">
                          {error}
                        </p>
                      )}
                      <Button
                        type="submit"
                        className="h-12 rounded-xl text-base font-bold"
                        disabled={loading}
                      >
                        {loading ? pendingLabel : submitLabel}
                        {!loading && <ArrowRight aria-hidden />}
                      </Button>
                      {signingIn && browserSupportsWebAuthn() && (
                        <>
                          <div className="flex items-center gap-3 text-xs text-muted-foreground">
                            <div className="h-px flex-1 bg-border" />
                            {t("auth-dialog-or")}
                            <div className="h-px flex-1 bg-border" />
                          </div>
                          <Button
                            type="button"
                            variant="outline"
                            className="h-auto min-h-11 rounded-xl font-semibold whitespace-normal"
                            disabled={loading}
                            onClick={handlePasskeySignIn}
                          >
                            <KeyRound aria-hidden />
                            {t("auth-dialog-sign-in-with-a-passkey")}
                          </Button>
                        </>
                      )}
                    </form>
                  </TabsContent>
                );
              })}
            </Tabs>
          </>
        )}
      </DialogContent>
    </Dialog>
  );
}
