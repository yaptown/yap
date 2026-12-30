import { useEffect, useState } from "react";
import type { CardContent, Language } from "../../../../yap-frontend-rs/pkg";
import { useWeapon } from "@/core/weapon";

/** What the card's meanings look like, once the course's drawings are here.
 * Asked for before the answer shows, so they're ready with it. */
export function useCardPictures(
  content: CardContent | undefined,
  targetLanguage: Language,
  nativeLanguage: Language,
) {
  const weapon = useWeapon();
  const [loaded, setLoaded] = useState<{ content: CardContent; pictures: string[] }>();
  useEffect(() => {
    if (content?.type !== "Gram") return;
    let cancelled = false;
    weapon.card_pictures({ targetLanguage, nativeLanguage }, content.meanings).then(
      (pictures) => !cancelled && setLoaded({ content, pictures }),
      () => {}, // The card does without.
    );
    return () => {
      cancelled = true;
    };
  }, [weapon, content, targetLanguage, nativeLanguage]);
  return loaded?.content === content ? loaded?.pictures : undefined;
}
