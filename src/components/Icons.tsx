import { Clock, Folder, FolderOpen, Notebook, Stack, Star, Tray, Trash } from "@phosphor-icons/react";

/** Icônes Phosphor (MIT). Les états actifs utilisent la graisse « fill ». */
interface IconProps {
  size?: number;
  className?: string;
}

export function FolderGlyph({ system, open, size = 18 }: IconProps & { system?: boolean; open?: boolean }) {
  const Cmp = system ? Tray : open ? FolderOpen : Folder;
  return <Cmp size={size} weight="fill" className="folder-glyph" aria-hidden />;
}

export const SmartIcons = {
  all: <Stack size={17} weight="duotone" aria-hidden />,
  favorites: <Star size={17} weight="fill" className="star-glyph" aria-hidden />,
  recent: <Clock size={17} weight="duotone" aria-hidden />,
  trash: <Trash size={17} weight="duotone" aria-hidden />,
};

export function HeroIcon() {
  return <Notebook size={46} weight="duotone" aria-hidden />;
}
