export const SPACE_KINDS = [
  { value: "aula", label: "Aula" },
  { value: "taller-electromecanica", label: "Taller de Electromecánica" },
  { value: "salon-computo", label: "Salón de Cómputo" },
  { value: "laboratorio-robotica", label: "Laboratorio de Robótica" },
  { value: "laboratorio-electronica", label: "Laboratorio de Electrónica" },
  { value: "taller-dibujo", label: "Taller de Dibujo" },
] as const;

export type SpaceKind = (typeof SPACE_KINDS)[number]["value"];

export function spaceKindLabel(value: string): string {
  return SPACE_KINDS.find((kind) => kind.value === value)?.label ?? value;
}
