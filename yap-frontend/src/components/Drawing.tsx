import type { ImgHTMLAttributes } from "react";

/** An animated SVG, in an `img` so its styles stay its own. */
export function Drawing({ svg, ...props }: { svg: string } & Omit<ImgHTMLAttributes<HTMLImageElement>, "src">) {
  // The keyframes are all a drawing's `<style>` holds, and Chrome plays them in an `img`
  // whatever the reader's motion setting.
  const still = matchMedia("(prefers-reduced-motion: reduce)").matches;
  // A data URL also works in copies of the element that outlive this one, as a page turn makes.
  return (
    <img
      src={`data:image/svg+xml,${encodeURIComponent(still ? svg.replace(/<style>.*?<\/style>/s, "") : svg)}`}
      draggable={false}
      {...props}
    />
  );
}
