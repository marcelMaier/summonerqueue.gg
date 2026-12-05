export interface ChampionEntry {
  id: number;
  key: string;
  name: string;
  tags: string[];
}

export interface SummonerSpellEntry {
  id: number;
  key: string;
  name: string;
}

export const FALLBACK_VERSION = "15.1.1";

export const SUMMONER_SPELLS: SummonerSpellEntry[] = [
  { id: 4, key: "SummonerFlash", name: "Flash" },
  { id: 32, key: "SummonerSnowball", name: "Mark (ARAM)" },
  { id: 14, key: "SummonerDot", name: "Ignite" },
  { id: 12, key: "SummonerTeleport", name: "Teleport" },
  { id: 11, key: "SummonerSmite", name: "Smite" },
  { id: 7, key: "SummonerHeal", name: "Heal" },
  { id: 21, key: "SummonerBarrier", name: "Barrier" },
  { id: 3, key: "SummonerExhaust", name: "Exhaust" },
  { id: 6, key: "SummonerHaste", name: "Ghost" },
  { id: 1, key: "SummonerBoost", name: "Cleanse" },
];

export const ROLES = [
  { id: "TOP", label: "Top", short: "TOP", cdragon: "top" },
  { id: "JUNGLE", label: "Jungle", short: "JGL", cdragon: "jungle" },
  { id: "MIDDLE", label: "Mid", short: "MID", cdragon: "middle" },
  { id: "BOTTOM", label: "Bot", short: "BOT", cdragon: "bottom" },
  { id: "UTILITY", label: "Support", short: "SUP", cdragon: "utility" },
  { id: "FILL", label: "Auffüllen", short: "FILL", cdragon: "fill" },
];

export function roleIconUrl(roleId: string): string | null {
  const upper = roleId.toUpperCase();
  const map: Record<string, string> = {
    TOP: "top",
    JUNGLE: "jungle",
    MIDDLE: "middle",
    MID: "middle",
    BOTTOM: "bottom",
    BOT: "bottom",
    ADC: "bottom",
    UTILITY: "utility",
    SUPPORT: "utility",
    FILL: "fill",
  };
  const key = map[upper];
  if (!key) return null;
  return `https://raw.communitydragon.org/latest/plugins/rcp-fe-lol-clash/global/default/assets/images/position-selector/positions/icon-position-${key}.png`;
}

export function formatRoleLabel(roleId: string): string {
  const found = ROLES.find((r) => r.id === roleId.toUpperCase());
  if (found) return found.label;
  if (!roleId || roleId === "UNSELECTED") return "—";
  return roleId;
}

export const RUNE_TREES: Record<number, { name: string; color: string }> = {
  8000: { name: "Präzision", color: "#C8AA6E" },
  8100: { name: "Dominanz", color: "#D13639" },
  8200: { name: "Zauberei", color: "#8B7CE8" },
  8300: { name: "Inspiration", color: "#49AAB9" },
  8400: { name: "Entschlossenheit", color: "#6BC26B" },
};

export const FALLBACK_CHAMPIONS: ChampionEntry[] = [
  { id: 266, key: "Aatrox", name: "Aatrox", tags: ["Fighter"] },
  { id: 103, key: "Ahri", name: "Ahri", tags: ["Mage", "Assassin"] },
  { id: 84, key: "Akali", name: "Akali", tags: ["Assassin"] },
  { id: 51, key: "Caitlyn", name: "Caitlyn", tags: ["Marksman"] },
  { id: 122, key: "Darius", name: "Darius", tags: ["Fighter"] },
  { id: 81, key: "Ezreal", name: "Ezreal", tags: ["Marksman"] },
  { id: 86, key: "Garen", name: "Garen", tags: ["Fighter"] },
  { id: 104, key: "Graves", name: "Graves", tags: ["Marksman"] },
  { id: 222, key: "Jinx", name: "Jinx", tags: ["Marksman"] },
  { id: 145, key: "Kaisa", name: "Kai'Sa", tags: ["Marksman"] },
  { id: 64, key: "LeeSin", name: "Lee Sin", tags: ["Fighter", "Assassin"] },
  { id: 89, key: "Leona", name: "Leona", tags: ["Tank", "Support"] },
  { id: 99, key: "Lux", name: "Lux", tags: ["Mage", "Support"] },
  { id: 11, key: "MasterYi", name: "Master Yi", tags: ["Assassin"] },
  { id: 555, key: "Pyke", name: "Pyke", tags: ["Support", "Assassin"] },
  { id: 412, key: "Thresh", name: "Thresh", tags: ["Support"] },
  { id: 254, key: "Vi", name: "Vi", tags: ["Fighter"] },
  { id: 157, key: "Yasuo", name: "Yasuo", tags: ["Fighter", "Assassin"] },
  { id: 777, key: "Yone", name: "Yone", tags: ["Fighter", "Assassin"] },
  { id: 238, key: "Zed", name: "Zed", tags: ["Assassin"] },
];

export interface RuneIconEntry {
  name: string;
  iconUrl: string;
}

export async function loadDDragonData(locale = "en_US"): Promise<{
  version: string;
  champions: ChampionEntry[];
  runeIcons: Record<number, RuneIconEntry>;
}> {
  try {
    const vRes = await fetch("https://ddragon.leagueoflegends.com/api/versions.json");
    const versions: string[] = await vRes.json();
    const version = versions[0] || FALLBACK_VERSION;

    const [cRes, rRes] = await Promise.all([
      fetch(`https://ddragon.leagueoflegends.com/cdn/${version}/data/${locale}/champion.json`),
      fetch(`https://ddragon.leagueoflegends.com/cdn/${version}/data/${locale}/runesReforged.json`),
    ]);
    const cJson = await cRes.json();
    const list: ChampionEntry[] = Object.values(cJson.data).map((c: any) => ({
      id: Number(c.key),
      key: c.id,
      name: c.name,
      tags: c.tags || [],
    }));
    list.sort((a, b) => a.name.localeCompare(b.name, "de"));

    const runeIcons: Record<number, RuneIconEntry> = {};
    if (rRes.ok) {
      const trees: any[] = await rRes.json();
      for (const tree of trees) {
        if (tree.id && tree.icon) {
          runeIcons[Number(tree.id)] = {
            name: tree.name || "",
            iconUrl: `https://ddragon.leagueoflegends.com/cdn/img/${tree.icon}`,
          };
        }
        for (const slot of tree.slots || []) {
          for (const rune of slot.runes || []) {
            if (rune.id && rune.icon) {
              runeIcons[Number(rune.id)] = {
                name: rune.name || "",
                iconUrl: `https://ddragon.leagueoflegends.com/cdn/img/${rune.icon}`,
              };
            }
          }
        }
      }
    }

    return { version, champions: list, runeIcons };
  } catch {
    return { version: FALLBACK_VERSION, champions: FALLBACK_CHAMPIONS, runeIcons: {} };
  }
}

export function champIconUrl(version: string, champKey: string): string {
  return `https://ddragon.leagueoflegends.com/cdn/${version}/img/champion/${champKey}.png`;
}

export function spellIconUrl(version: string, spellKey: string): string {
  return `https://ddragon.leagueoflegends.com/cdn/${version}/img/spell/${spellKey}.png`;
}

export function profileIconUrl(version: string, iconId: number): string {
  return `https://ddragon.leagueoflegends.com/cdn/${version}/img/profileicon/${iconId}.png`;
}
