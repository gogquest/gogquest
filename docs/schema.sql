-- ============================================
-- GOGquest ($GOG) — Supabase Schema
-- Paste this in: Supabase > SQL Editor > Run
-- ============================================

-- Waitlist table
CREATE TABLE IF NOT EXISTS waitlist (
  id              BIGSERIAL PRIMARY KEY,
  wallet_address  TEXT NOT NULL,
  x_handle        TEXT,
  email           TEXT,
  ip_address      TEXT,
  created_at      TIMESTAMPTZ DEFAULT NOW()
);

-- Unique constraints (prevent duplicate submissions)
CREATE UNIQUE INDEX IF NOT EXISTS waitlist_wallet_unique
  ON waitlist (LOWER(wallet_address));

CREATE UNIQUE INDEX IF NOT EXISTS waitlist_email_unique
  ON waitlist (LOWER(email))
  WHERE email IS NOT NULL AND email != '';

CREATE UNIQUE INDEX IF NOT EXISTS waitlist_x_unique
  ON waitlist (LOWER(x_handle))
  WHERE x_handle IS NOT NULL AND x_handle != '';

-- Index for fast count queries
CREATE INDEX IF NOT EXISTS waitlist_created_idx
  ON waitlist (created_at DESC);

-- ============================================
-- Row Level Security
-- ============================================

ALTER TABLE waitlist ENABLE ROW LEVEL SECURITY;

-- Allow anyone to INSERT (public signup)
CREATE POLICY "allow_public_insert" ON waitlist
  FOR INSERT TO anon
  WITH CHECK (true);

-- Block public SELECT (admin only via service role)
CREATE POLICY "block_public_select" ON waitlist
  FOR SELECT TO anon
  USING (false);

-- ============================================
-- Helper: get total count (callable via RPC)
-- ============================================

CREATE OR REPLACE FUNCTION get_waitlist_count()
RETURNS INTEGER
LANGUAGE sql
SECURITY DEFINER
AS $$
  SELECT COUNT(*)::INTEGER FROM waitlist;
$$;

GRANT EXECUTE ON FUNCTION get_waitlist_count() TO anon;
