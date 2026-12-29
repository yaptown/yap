import { Card } from "@/components/ui/card";
import { Link } from "react-router-dom";
import { SiteFooter } from "@/components/site-footer";

const CONTACT_EMAIL = "support@yap.town";

export function PrivacyPage() {
  return (
    <div className="max-w-2xl mx-auto">
      <div className="flex flex-col items-center justify-center p-4 gap-4">
        <div className="flex items-center mb-4 gap-2 w-full">
          <Link to="/" className="text-2xl">
            ←
          </Link>
          <h1 className="text-3xl font-bold">Privacy Policy</h1>
        </div>

        <Card className="max-w-2xl w-full p-8 gap-2 text-muted-foreground">
          <div className="px-2 space-y-2">
            <p>
              Yap.Town is a language-learning app built and operated by André
              Popovitch. The short version: we collect what's needed to teach
              you a language and sync your progress between devices, we don't
              sell your data, we don't run ads, and there are no advertising or
              analytics trackers on the site.
            </p>
            <p className="text-sm">Effective December 28, 2026.</p>
          </div>
        </Card>

        <Card className="max-w-2xl w-full p-8 gap-2 text-muted-foreground">
          <h2 className="text-xl font-semibold text-foreground mb-2">
            What we collect
          </h2>
          <div className="px-2 space-y-2">
            <p>
              <span className="text-foreground">Account.</span> Your email
              address and password (stored hashed by our auth provider). If
              you add a passkey, our auth provider stores its public key; we
              never receive the private key or your biometric data. You can
              optionally add a display name and bio, which are visible to
              other users.
            </p>
            <p>
              <span className="text-foreground">Learning activity.</span> The
              words you add, your reviews and ratings, streaks, XP, where you
              are in each book, the story endings you've found, and course selection. This is the heart of the
              app: it's stored on our servers so your progress syncs between devices, and a copy lives
              on your device so yap works offline. Each device gets a random
              identifier, created by yap and synced with your activity, so
              your devices' histories can be merged; it isn't your phone's
              hardware or advertising identifier.
            </p>
            <p>
              <span className="text-foreground">Books.</span> Downloaded books and
              your reader theme and text-size preferences stay on this device.
              Your chapter and paragraph reading position is learning activity,
              so it syncs to your account when you're signed in.
            </p>
            <p>
              <span className="text-foreground">Social.</span> Who you follow
              and who follows you.
            </p>
            <p>
              <span className="text-foreground">Practice audio and answers.</span>{" "}
              When you use pronunciation practice on the website, your
              microphone recording is sent to our server and to AI providers to
              generate feedback (the iOS app doesn't use the microphone). When
              you type answers to challenges, the answer is sent to AI
              providers for grading. When you tap a word in a book, the paragraph
              and tapped word are sent through our server to Google Gemini for
              translation and explanation. Questions you type in the book tutor
              and the conversation so far are also sent to Gemini to answer you.
              What you type to choose in a story may be sent to Gemini with the
              scene, to work out which choice you meant.
              If Gemini fails, we may send the same answers, or book text and
              conversation, to OpenAI instead.
              Story playback uses your browser or device’s speech service,
              which may process the published story line online. We don’t send
              your typed replies to that service.
              The iOS app also saves unfinished typed
              answers, tapped-word hints, and grading results locally on your
              device so you can resume an interrupted review. That pending
              review is cleared when you continue. These are processed to give you feedback,
              not to build a profile of you. Audio we generate for sentences is
              kept in a shared cache on Cloudflare so it doesn't have to be
              generated again for the next learner; those clips are keyed by
              the sentence text alone and contain nothing about you.
            </p>
            <p>
              <span className="text-foreground">Issue reports.</span> When you
              report a problem with a sentence or card, we store what you wrote
              with your account and the sentence it's about, so we can fix it.
            </p>
            <p>
              <span className="text-foreground">Exported Anki decks.</span>{" "}
              When you make an Anki deck, we record the course, the options you chose,
              and your account if you were signed in.
              Your local learning history also records the exported deck's identifier,
              options, words, and sentences, including when signed out. This history
              syncs to your account when signed in.
              The deck is assembled in your browser from your learning history.
              Our servers store the exported package for 8 days so you can import
              it with a download link, then delete it. Anyone with the link can
              download the package during that time.
              Audio is generated and bundled when the deck is built; movie clips
              stream from clips.yap.town.
            </p>
            <p>
              <span className="text-foreground">Reminders.</span> If you turn
              on notifications on the website or in the iOS app, your
              browser's or device's push token is registered with OneSignal
              under your account ID. While you're signed in, we store a
              schedule of upcoming reminders (their time, title, and text,
              such as how many cards you have due) and send each one through
              OneSignal. The iOS app also remembers on your device when it last
              asked you to turn reminders on. You can turn reminders off any
              time in your browser's or device's settings.
            </p>
            <p>
              <span className="text-foreground">Technical.</span> We use Sentry
              for error and performance monitoring on the site and in the iOS app
              so we can fix crashes. Error
              reports can include your IP address and device information. Neither the
              website nor the iOS app records session replays.
            </p>
          </div>
        </Card>

        <Card className="max-w-2xl w-full p-8 gap-2 text-muted-foreground">
          <h2 className="text-xl font-semibold text-foreground mb-2">
            Services we rely on
          </h2>
          <div className="px-2 space-y-2">
            <p>
              We don't run our own data centers. These providers process data
              on our behalf, each only for the purpose listed:
            </p>
            <ul className="list-disc pl-5 space-y-1">
              <li>Supabase — accounts, authentication, and the database</li>
              <li>
                Cloudflare — hosting, content delivery, and speech recognition
                used to check that generated audio says what it should
              </li>
              <li>Fly.io — backend servers</li>
              <li>Sentry — error and performance monitoring</li>
              <li>Resend — sending emails, such as notifications</li>
              <li>OneSignal — sending reminder notifications</li>
              <li>Amazon Web Services — some backend processing and storage</li>
              <li>
                AI providers (Google, OpenAI, ElevenLabs) — grading practice
                answers, pronunciation feedback, book translations and tutoring,
                and generating audio
              </li>
            </ul>
          </div>
        </Card>

        <Card className="max-w-2xl w-full p-8 gap-2 text-muted-foreground">
          <h2 className="text-xl font-semibold text-foreground mb-2">
            AI assistants you connect
          </h2>
          <div className="px-2 space-y-2">
            <p>
              You can connect AI assistants like Claude or ChatGPT to your yap
              account through our{" "}
              <Link to="/mcp" className="underline text-foreground">
                connector
              </Link>
              . If you do, that assistant can see your deck, stats, and
              dictionary, and can add cards and log reviews on your behalf —
              only after you approve the connection while signed in. Through
              the connector, an assistant can also keep a study map for you on
              any subject: the concepts, how they relate, which ones you
              already know, and each quiz it gives you (the question, your
              answer, its score, and its notes). It can also save plain-text
              documents you give it and link them to concepts. These are
              stored with your account so the assistant can pick up where you
              left off. Your
              conversations with the assistant happen in that provider's
              product and are governed by its privacy policy, not this one; we
              only receive the requests the assistant makes to your account.
            </p>
          </div>
        </Card>

        <Card className="max-w-2xl w-full p-8 gap-2 text-muted-foreground">
          <h2 className="text-xl font-semibold text-foreground mb-2">
            Retention and deletion
          </h2>
          <div className="px-2 space-y-2">
            <p>
              We keep your data for as long as your account exists. You can
              delete your account at any time with "Delete account", in the
              account menu on the website or in Settings in the iOS app. That
              removes your account, learning history, and issue reports from
              our live systems right away, and from backups as they rotate out;
              it also clears the copy on the device you delete from. You can
              also email{" "}
              <a
                href={`mailto:${CONTACT_EMAIL}`}
                className="underline text-foreground"
              >
                {CONTACT_EMAIL}
              </a>{" "}
              from your account's email address to have it deleted. Copies on
              your other devices are under your control; clearing your
              browser's site data, or deleting the iOS app, removes them.
            </p>
            <p>
              You can also email us to access, export, or correct your data.
              If you're covered by GDPR, CCPA, or similar laws, these are the
              rights they give you, and we honor them for everyone regardless
              of where you live.
            </p>
          </div>
        </Card>

        <Card className="max-w-2xl w-full p-8 gap-2 text-muted-foreground">
          <h2 className="text-xl font-semibold text-foreground mb-2">
            Children
          </h2>
          <div className="px-2 space-y-2">
            <p>
              Yap.Town is not directed at children under 13, and you must be at
              least 13 to create an account. If you believe a child under 13
              has an account, contact us and we'll delete it.
            </p>
          </div>
        </Card>

        <Card className="max-w-2xl w-full p-8 gap-2 text-muted-foreground">
          <h2 className="text-xl font-semibold text-foreground mb-2">
            Changes and contact
          </h2>
          <div className="px-2 space-y-2">
            <p>
              If this policy changes, we'll update this page and its effective
              date; if the changes are significant we'll say so in the app.
              Questions, requests, or concerns:{" "}
              <a
                href={`mailto:${CONTACT_EMAIL}`}
                className="underline text-foreground"
              >
                {CONTACT_EMAIL}
              </a>
              .
            </p>
          </div>
        </Card>
      </div>
      <SiteFooter className="mx-4 mt-4" />
    </div>
  );
}
