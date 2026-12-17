import { ArrowLeft, ArrowUpRight, MessageCircle } from "lucide-react";
import { Link } from "react-router-dom";
import { rich } from "@/lib/i18n-react";
import { t } from "@/lib/i18n";
import castle from "@/assets/language-icons/deu.neuschwanstein-bare.svg";
import tower from "@/assets/language-icons/fra.eiffel-bare.svg";
import gate from "@/assets/language-icons/jpn.torii-bare.svg";
import tram from "@/assets/language-icons/por-pt.tram-bare.svg";
import { GitHubIcon, GITHUB_REPO_URL } from "@/components/GitHubIcon";
import { InstallPwaButton } from "@/components/InstallPwaButton";
import { AppStoreButton } from "@/components/AppStoreButton";
import { SiteFooter } from "@/components/site-footer";
import { ModeToggle } from "@/browse/mode-toggle";

function Skyline() {
  return (
    <div aria-hidden className="relative aspect-[2/1] w-full max-w-96">
      <div className="absolute bottom-0 left-[15%] aspect-square w-[50%] rounded-full [corner-shape:round] bg-[#ffda80] dark:bg-[#ffcd95]" />
      <img src={castle} alt="" className="absolute bottom-0 left-0 w-[34%]" />
      <img
        src={tower}
        alt=""
        className="absolute bottom-0 left-[20%] w-[53%]"
      />
      <img
        src={gate}
        alt=""
        className="absolute right-0 -bottom-[9%] w-[36%]"
      />
      <img
        src={tram}
        alt=""
        className="absolute -bottom-[4%] left-[47%] w-[26%]"
      />
    </div>
  );
}

export function AboutPage() {
  const sections = [
    {
      id: "philosophy",
      title: t("about-philosophy"),
      body: (
        <>
          <p className="font-heading text-xl leading-snug font-bold text-pretty sm:text-2xl">
            {t(
              "about-i-believe-that-efficient-and-effective-language-learning-options",
            )}
          </p>
          <p>
            {t(
              "about-the-most-famous-concepts-in-language-learning-are-spaced",
            )}
          </p>
        </>
      ),
    },
    {
      id: "how-it-works",
      title: t("about-how-it-works"),
      body: (
        <>
          <p>{t("about-yap-tries-to-keep-track-of-what-words-you")}</p>
          <p>
            {t(
              "about-furthermore-yap-selects-sentences-that-also-contain-words-that",
            )}
          </p>
          <p>
            {t(
              "about-this-approach-helps-you-build-vocabulary-and-grammar-intuition",
            )}
          </p>
        </>
      ),
    },
    {
      id: "offline",
      title: t("about-offline-first-pwa-and-ios-app"),
      body: (
        <>
          <p>{t("about-yap-town-works-fully-offline-this-means-you-can")}</p>
          <p>{t("about-to-make-use-of-this-install-the-ios-app-or")}</p>
          <div className="flex flex-wrap gap-3">
            <AppStoreButton />
            <InstallPwaButton size="default" />
          </div>
        </>
      ),
    },
    {
      id: "author",
      title: t("about-who-am-i"),
      body: (
        <>
          <p>
            {rich("about-created-by-author", {
              author: (
                <a
                  href="https://twitter.com/chadnauseam"
                  className="font-bold underline underline-offset-4"
                >
                  André Popovitch
                </a>
              ),
            })}
          </p>
          <div className="flex flex-wrap gap-x-6 gap-y-2 text-base font-bold">
            <a
              href={GITHUB_REPO_URL}
              className="inline-flex items-center gap-2 hover:underline"
            >
              <GitHubIcon className="size-5" />
              {t("about-view-on-github")}
            </a>
            <a
              href="https://discord.gg/mpgqfsH"
              className="inline-flex items-center gap-2 hover:underline"
            >
              <MessageCircle aria-hidden className="size-5" />
              {t("about-join-the-discord")}
            </a>
          </div>
          <figure className="flex flex-col gap-3 rounded-2xl border bg-card p-3 shadow-sm">
            <img
              src="/selfie.webp"
              alt={t("about-a-man-and-woman-dressed-formally-both-are-smiling")}
              width={2778}
              height={2084}
              loading="lazy"
              className="w-full rounded-lg"
            />
            <figcaption className="text-center text-base italic">
              {t("about-here-is-a-picture-of-me-and-my-girlfriend")}
            </figcaption>
          </figure>
        </>
      ),
    },
    {
      id: "credits",
      title: t("common-credits"),
      body: (
        <>
          <p>
            {t("about-yap-s-sentences-come-from-tatoeba-and-film-subtitles")}
          </p>
          <a
            href={`${GITHUB_REPO_URL}/blob/main/CREDITS.md`}
            className="inline-flex items-center gap-2 self-start font-bold underline underline-offset-4"
          >
            {t("about-see-the-full-credits-and-licences")}
            <ArrowUpRight aria-hidden className="size-5 shrink-0" />
          </a>
        </>
      ),
    },
  ];

  return (
    <div className="relative ml-[calc(50%-50vw)] -mb-4 w-screen">
      <header className="dark:bg-linear-to-b dark:from-[#a599cc] dark:to-[#eab6bd] dark:text-[#291831] dark:[--muted-foreground:#291831]">
        <div className="mx-auto flex max-w-5xl flex-col gap-6 px-5 pt-4 sm:px-10">
          <div className="flex items-center justify-between">
            <Link
              to="/"
              className="flex items-center gap-2 py-2 font-bold hover:underline"
            >
              <ArrowLeft aria-hidden className="size-5" />
              {t("common-home")}
            </Link>
            <ModeToggle />
          </div>
          <div className="grid items-center justify-items-center gap-6 md:grid-cols-[1.25fr_1fr]">
            <h1 className="font-heading text-center text-[clamp(2.35rem,6vw,4.75rem)] leading-none font-black tracking-[-0.055em] text-balance md:justify-self-start md:pb-6 md:text-left">
              {t("about-about-yap-town")}
            </h1>
            <Skyline />
          </div>
        </div>
      </header>
      <div className="relative border-t border-foreground/15 bg-[#fffafd] dark:bg-[#170e17]">
        <div className="mx-auto max-w-5xl px-5 sm:px-10">
          <div className="grid items-start gap-6 py-8 md:grid-cols-[minmax(0,1fr)_minmax(0,2.8fr)] md:gap-14 md:py-14">
            <nav
              aria-label={t("common-about")}
              className="flex flex-wrap justify-center gap-x-5 gap-y-3 border-b border-foreground/15 pb-6 md:sticky md:top-10 md:flex-col md:justify-start md:gap-4 md:border-0"
            >
              {sections.map(({ id, title }) => (
                <a
                  key={id}
                  href={`#${id}`}
                  className="text-sm font-bold underline decoration-foreground/25 underline-offset-4 hover:decoration-current md:text-base"
                >
                  {title}
                </a>
              ))}
            </nav>
            <article className="divide-y divide-foreground/15">
              {sections.map(({ id, title, body }) => (
                <section
                  key={id}
                  id={id}
                  className="flex scroll-mt-8 flex-col gap-4 py-8 leading-relaxed first:pt-0 last:pb-0 sm:py-10 sm:text-lg"
                >
                  <h2 className="text-3xl leading-tight font-extrabold tracking-tight text-balance sm:text-4xl">
                    {title}
                  </h2>
                  {body}
                </section>
              ))}
            </article>
          </div>
          <SiteFooter className="border-foreground/15" />
        </div>
      </div>
    </div>
  );
}
