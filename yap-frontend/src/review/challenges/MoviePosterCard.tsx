import type { ReactNode } from "react";
import { Card } from "@/components/ui/card";
import { Poster } from "@/browse/Poster";
import { TargetLanguageText } from "@/components/TargetLanguageText";
import type { Deck, MovieMetadataBasic } from "../../../../yap-frontend-rs/pkg";

interface MoviePosterCardProps {
  movie: MovieMetadataBasic;
  deck: Deck;
  className?: string;
  raised?: boolean;
  overlayExtra?: ReactNode;
  children?: ReactNode;
}

export function MoviePosterCard({
  movie,
  deck,
  className,
  raised,
  overlayExtra,
  children,
}: MoviePosterCardProps) {
  return (
    <Card
      key={movie.id}
      variant={raised ? "raised" : "opaque"}
      className={`overflow-hidden p-0 transition-all group gap-0${className ? ` ${className}` : ""}`}
      animate
    >
      {/* Skip painting off-screen posters: "show all movies" can hold
          hundreds, and Chromium evicts tiles and leaves holes. The aspect
          ratio sizes the box, so skipping its contents can't shift layout. */}
      <div className="relative aspect-[2/3] bg-muted [content-visibility:auto]">
        <Poster movieId={movie.id} deck={deck} alt={movie.title} />
        <div className="absolute inset-0 bg-gradient-to-t from-black/80 via-black/20 to-transparent opacity-0 group-hover:opacity-100 transition-opacity">
          {movie.rotten_tomatoes_score !== undefined && (
            <div className="absolute top-2 right-2 flex items-center gap-1 rounded-full bg-black/60 px-2 py-0.5 text-xs font-semibold text-white">
              <span>🍅</span>
              <span>{movie.rotten_tomatoes_score}%</span>
            </div>
          )}
          <div className="absolute bottom-0 left-0 right-0 p-3">
            <div className="text-white text-sm font-semibold line-clamp-2">
              <TargetLanguageText language={deck.get_target_language()}>
                {movie.title}
              </TargetLanguageText>
            </div>
            {movie.year && (
              <div className="text-white/70 text-xs mt-1">{movie.year}</div>
            )}
            {overlayExtra}
          </div>
        </div>
      </div>
      {children}
    </Card>
  );
}
