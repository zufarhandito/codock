export const SITE = {
  name: 'Codock',
  domain: 'distnc.my.id',
  latestVersion: '0.4.0',
  githubRepo: 'https://github.com/zufarhandito/codock',
  releasesUrl: 'https://github.com/zufarhandito/codock/releases/latest',
  serverHealthUrl: 'https://codock.distnc.my.id/health',
  serverWsUrl: 'wss://codock.distnc.my.id/ws',
  sha256: 'dfbf102e6eb4f598c785d80df0919cefa1d994cd5dafdd789d80b19b58c231ed',
  support: {
    trakteer: 'https://trakteer.id/',
    saweria: 'https://saweria.co/',
    kofi: 'https://ko-fi.com/',
  },
} as const;

export const BIOMES = {
  riverbank: {
    img: '/images/rust_peek_2x.png',
    icon: '/images/sprites/decor_coffee_16x16.png',
    label: 'Cozy Riverbank',
    name: { id: 'Cozy Riverbank', en: 'Cozy Riverbank' },
    desc: {
      id: 'Sungai pedesaan hangat dengan dermaga kayu cedar, katak maskot Si Kodock yang bisa diklik untuk luck blessing, dan alunan angin sepoi.',
      en: 'Warm countryside riverbank with a cedar pier, clickable Si Kodock frog for +15% luck blessings, and calm sunlit waters.',
    },
    fish: ['fish_koi_16x16.png', 'fish_golden_carp_16x16.png', 'fish_spirit_koi_16x16.png'],
  },
  bamboo: {
    img: '/images/rust_bamboo_gorge_day_misty_2x.png',
    icon: '/images/sprites/scenery_bamboo_shoot_12x10.png',
    label: 'Bamboo Mist',
    name: { id: 'Bamboo Mist Gorge', en: 'Bamboo Mist Gorge' },
    desc: {
      id: 'Ngarai bambu berkabut tipis dengan lentera batu Toro, air pirus jernih, dan spesies langka seperti Mist Dragon.',
      en: 'Misty bamboo canyon with glowing stone Toro lanterns, jade waters, and rare mountain species like the Mist Dragon.',
    },
    fish: ['fish_mist_dragon_16x16.png', 'fish_koi_16x16.png', 'fish_spirit_koi_16x16.png'],
  },
  coral: {
    img: '/images/rust_coral_cove_day_2x.png',
    icon: '/images/sprites/scenery_coral_cluster_20x16.png',
    label: 'Coral Cove',
    name: { id: 'Coral Cove', en: 'Coral Cove' },
    desc: {
      id: 'Teluk tropis dengan terumbu karang warna-warni bawah air, pohon kelapa bergoyang, dan lentera pantai hangat di senja hari.',
      en: 'Sunlit tropical cove with vibrant underwater coral reefs, swaying palms, and warm beach lanterns at dusk.',
    },
    fish: ['fish_clownfish_16x16.png', 'fish_seahorse_16x16.png', 'fish_pearl_manta_16x16.png'],
  },
  maple: {
    img: '/images/rust_maple_vale_day_2x.png',
    icon: '/images/sprites/decor_maple_lamp_16x16.png',
    label: 'Maple Vale',
    name: { id: 'Maple Vale', en: 'Maple Vale' },
    desc: {
      id: 'Desa musim gugur bertingkat (180x135) dengan daun maple gugur serta Rusa & Rubah Merah yang bisa dielus langsung di diorama!',
      en: 'Tall asymmetrical autumn village (180x135) with drifting maple leaves and pettable Stag Deer & Red Fox wildlife!',
    },
    fish: ['fish_ember_koi_16x16.png', 'fish_golden_carp_16x16.png', 'fish_koi_16x16.png'],
  },
  frostpine: {
    img: '/images/rust_frostpine_day_2x.png',
    icon: '/images/sprites/decor_yuzu_tub_16x16.png',
    label: 'Frostpine Valley',
    name: { id: 'Frostpine Valley', en: 'Frostpine Valley' },
    desc: {
      id: 'Lembah pinus bersalju dengan pemandian air panas Yuzu tempat Capybara berendam, burung Shima-Enaga, kabut lembut, dan salju lebat!',
      en: 'Snowy pine valley with a steaming Yuzu hot spring Capybara, fluffy Shima-Enaga bird, silky mist, and cozy snowfall!',
    },
    fish: ['fish_aurora_trout_16x16.png', 'fish_celestial_sturgeon_16x16.png', 'fish_spirit_koi_16x16.png'],
  },
} as const;

export const CHANGELOG = [
  {
    version: 'v0.4.0',
    date: '2026-12-03',
    badge: 'LATEST RELEASE',
    title: {
      id: 'Cozy Room Multiplayer (Phase M1) & Server Jakarta Permanen',
      en: 'Cozy Room Multiplayer (Phase M1) & Permanent Jakarta Server',
    },
    items: {
      id: [
        'Host + 3 Tamu terlihat langsung di diorama di seluruh 5 biome (lengkap dengan Paper-Doll, joran, perahu, & bobber).',
        'Bebas Mampir ke Biome Host (Free Biome Visiting) tanpa merusak progres unlock solo.',
        'Komunikasi 3 lapis (6 Pixel Emotes, 6 Quick Phrases, Chat 80 karakter) 100% RAM-only — otomatis terhapus saat room ditutup.',
        '1-Klik Auto-Connect ke server Jakarta permanen (wss://codock.distnc.my.id/ws) + dukungan Ctrl+V paste di semua text input.',
      ],
      en: [
        'Host + 3 Guests rendered live on the diorama across all 5 biomes with real Paper-Doll outfits, rods, boats & bobbers.',
        'Free Biome Visiting lets guests fish in locked Host biomes without skipping solo progression.',
        '3-tier ephemeral communication (6 Pixel Emotes, 6 Quick Phrases, 80-char custom chat) strictly in RAM — auto-wiped on close.',
        '1-Click Auto-Connect to permanent Jakarta server (wss://codock.distnc.my.id/ws) + universal Ctrl+V clipboard paste.',
      ],
    },
  },
  {
    version: 'v0.3.0',
    date: '2026-12-02',
    badge: 'RELEASED',
    title: {
      id: 'Biome 5 — Frostpine Valley (Lembah Pinus Salju)',
      en: 'Biome 5 — Frostpine Valley',
    },
    items: {
      id: [
        'Biome musim dingin 180x135 dengan 4 lapis kabut tenang, salju lebat saat hujan, dan 8 spesies ikan musim dingin.',
        'Satwa ramah yang bisa dielus: Capybara Yuzu Onsen & burung Shima-Enaga, plus Chapter 5 Journal & Bundle #5 (Yuzu Tub).',
        'Radio Biome baru: BIOME: FROST (62 BPM Winter Celesta) + 4-Edge Winter Smart Notch.',
      ],
      en: [
        '180x135 winter valley biome with 4-plane silky mist, heavy cozy snowfall, and 8 native winter fish species.',
        'Pettable winter wildlife: Yuzu Onsen Capybara & Shima-Enaga bird, plus Story Chapter 5 & Bundle #5 (Yuzu Tub).',
        'New Biome Radio station: BIOME: FROST (62 BPM Winter Celesta) + 4-Edge Winter Smart Notch.',
      ],
    },
  },
  {
    version: 'v0.2.0',
    date: '2026-11-30',
    badge: 'RELEASED',
    title: {
      id: 'Cozy Lo-Fi Audio Studio, Quick Popovers & Custom Timer',
      en: 'Cozy Lo-Fi Audio Studio, Quick Popovers & Custom Timer',
    },
    items: {
      id: [
        'Mesin musik prosedural Pure Rust (Lo-Fi, Piano, 8-Bit, Biome Radio) + mixer Hujan, Api Unggun, Vinyl, & Brown Noise.',
        '1-Klik Quick Popovers (Tasks, Agenda, Audio), target fokus kustom, & toggle Launch on Windows Startup.',
      ],
      en: [
        'Pure-Rust procedural music engine (Lo-Fi, Piano, 8-Bit, Biome Radio) + Rain, Campfire, Vinyl, & Brown Noise mixer.',
        '1-Click Quick Popovers (Tasks, Agenda, Audio), custom focus goals, & Windows Startup toggle.',
      ],
    },
  },
] as const;
