-- ============================================
-- GOGquest — Quest & Submission Schema
-- Paste di Supabase > SQL Editor > Run
-- (Jalankan SETELAH schema.sql waitlist)
-- ============================================

-- ── QUESTS TABLE ──────────────────────────────
CREATE TABLE IF NOT EXISTS quests (
  id              BIGSERIAL PRIMARY KEY,
  title           TEXT NOT NULL,
  description     TEXT NOT NULL,
  category        TEXT NOT NULL CHECK (category IN ('Design','Dev','Content','Research','Other')),
  reward_sol      NUMERIC(10,4) NOT NULL CHECK (reward_sol > 0),
  deadline        TIMESTAMPTZ NOT NULL,
  poster_wallet   TEXT NOT NULL,
  contact         TEXT,                        -- X handle or Telegram
  attachment_url  TEXT,                        -- link to brief/reference
  rarity          TEXT DEFAULT 'Common' CHECK (rarity IN ('Common','Rare','Epic','Legendary')),
  status          TEXT DEFAULT 'open' CHECK (status IN ('open','claimed','completed','cancelled')),
  claimed_by      TEXT,                        -- hunter wallet
  claimed_at      TIMESTAMPTZ,
  created_at      TIMESTAMPTZ DEFAULT NOW()
);

-- Indexes
CREATE INDEX IF NOT EXISTS quests_status_idx   ON quests (status);
CREATE INDEX IF NOT EXISTS quests_category_idx ON quests (category);
CREATE INDEX IF NOT EXISTS quests_poster_idx   ON quests (poster_wallet);
CREATE INDEX IF NOT EXISTS quests_created_idx  ON quests (created_at DESC);

-- ── SUBMISSIONS TABLE ─────────────────────────
CREATE TABLE IF NOT EXISTS submissions (
  id              BIGSERIAL PRIMARY KEY,
  quest_id        BIGINT NOT NULL REFERENCES quests(id) ON DELETE CASCADE,
  hunter_wallet   TEXT NOT NULL,
  deliverable_url TEXT NOT NULL,              -- link to work (GitHub, Drive, etc.)
  notes           TEXT,                       -- hunter's notes to judge
  verdict         TEXT DEFAULT 'pending' CHECK (verdict IN ('pending','gold','grave')),
  verdict_note    TEXT,
  submitted_at    TIMESTAMPTZ DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS submissions_quest_idx   ON submissions (quest_id);
CREATE INDEX IF NOT EXISTS submissions_hunter_idx  ON submissions (hunter_wallet);
CREATE INDEX IF NOT EXISTS submissions_verdict_idx ON submissions (verdict);

-- ── RLS ───────────────────────────────────────
ALTER TABLE quests      ENABLE ROW LEVEL SECURITY;
ALTER TABLE submissions ENABLE ROW LEVEL SECURITY;

-- Anyone can read open quests
CREATE POLICY "public_read_quests" ON quests
  FOR SELECT TO anon USING (true);

-- Anyone can insert a quest
CREATE POLICY "public_insert_quest" ON quests
  FOR INSERT TO anon WITH CHECK (true);

-- Anyone can read submissions (for quest board)
CREATE POLICY "public_read_submissions" ON submissions
  FOR SELECT TO anon USING (true);

-- Anyone can insert a submission
CREATE POLICY "public_insert_submission" ON submissions
  FOR INSERT TO anon WITH CHECK (true);

-- ── AUTO RARITY FUNCTION ──────────────────────
-- Assigns rarity based on SOL reward amount
CREATE OR REPLACE FUNCTION assign_rarity()
RETURNS TRIGGER LANGUAGE plpgsql AS $$
BEGIN
  IF NEW.reward_sol >= 20 THEN
    NEW.rarity := 'Legendary';
  ELSIF NEW.reward_sol >= 5 THEN
    NEW.rarity := 'Epic';
  ELSIF NEW.reward_sol >= 1 THEN
    NEW.rarity := 'Rare';
  ELSE
    NEW.rarity := 'Common';
  END IF;
  RETURN NEW;
END;
$$;

CREATE TRIGGER set_rarity
  BEFORE INSERT ON quests
  FOR EACH ROW EXECUTE FUNCTION assign_rarity();

-- ── STATS RPC ─────────────────────────────────
CREATE OR REPLACE FUNCTION get_quest_stats()
RETURNS JSON LANGUAGE sql SECURITY DEFINER AS $$
  SELECT json_build_object(
    'total',     (SELECT COUNT(*) FROM quests),
    'open',      (SELECT COUNT(*) FROM quests WHERE status = 'open'),
    'claimed',   (SELECT COUNT(*) FROM quests WHERE status = 'claimed'),
    'completed', (SELECT COUNT(*) FROM quests WHERE status = 'completed'),
    'total_sol', (SELECT COALESCE(SUM(reward_sol),0) FROM quests WHERE status = 'open')
  );
$$;

GRANT EXECUTE ON FUNCTION get_quest_stats() TO anon;
