-- A chapter's illustrations, in reading order: [{after, file, width, height, alt}], where
-- `after` is the index of the paragraph each one follows and `file` a content-addressed key
-- on the packs CDN. They hang off the chapter, not its texts, so every language shares them
-- and paragraph indices, which are saved reading positions, stay as they are.
ALTER TABLE public.book_chapters ADD COLUMN pictures JSONB NOT NULL DEFAULT '[]'
  CHECK (jsonb_typeof(pictures) = 'array');

-- Pictures go in the structure, where apps that don't know them ignore them.
CREATE OR REPLACE FUNCTION public.book_edition(requested_language TEXT, requested_slug TEXT)
RETURNS JSONB LANGUAGE sql STABLE SECURITY INVOKER SET search_path = '' AS $$
 SELECT jsonb_build_object(
   'book', jsonb_build_object('slug', b.slug, 'title', b.title, 'author', b.author,
     'original_language', b.original_language, 'copyright', b.copyright,
     'chapters', coalesce((SELECT jsonb_agg(jsonb_build_object(
       'position', c.position, 'language', t.language, 'title', t.title,
       'machine_translated', t.machine_translated, 'paragraphs', t.paragraphs) ORDER BY c.position)
       FROM public.book_chapters c JOIN public.chapter_texts t ON t.chapter_id = c.id
       WHERE c.book_id = b.id AND t.language = requested_language), '[]'::jsonb)),
   'structure', coalesce((SELECT jsonb_agg(jsonb_build_object('position', c.position,
       'part_start', c.part_start, 'part', p.title, 'pictures', c.pictures) ORDER BY c.position)
     FROM public.book_chapters c
     LEFT JOIN public.book_parts p ON p.book_id = b.id AND p.start = c.part_start
       AND p.language = requested_language
     WHERE c.book_id = b.id), '[]'::jsonb))
 FROM public.books b WHERE b.slug = requested_slug AND b.owner_id IS NULL;
$$;
