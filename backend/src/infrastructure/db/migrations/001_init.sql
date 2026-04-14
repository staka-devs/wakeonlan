-- ─── machines ───────────────────────────────────────────────────────────────
-- WoL 送信に必要な情報のみを持つ。ステータス確認先は check_hosts に分離。
CREATE TABLE machines (
    id                SERIAL PRIMARY KEY,
    name              VARCHAR(100) NOT NULL,
    mac_address       TEXT NOT NULL UNIQUE,
    broadcast_address TEXT NOT NULL DEFAULT '255.255.255.255',
    wol_port          SMALLINT NOT NULL DEFAULT 9,
    description       TEXT,
    created_at        TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at        TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ─── check_hosts ────────────────────────────────────────────────────────────
-- 死活確認先ホスト (ICMP ping)。1 マシンに対して 0 または 1 件。
-- machines とは別テーブルにすることで machines の NULL 列を排除 (3NF)。
CREATE TABLE check_hosts (
    id          SERIAL PRIMARY KEY,
    machine_id  INTEGER NOT NULL UNIQUE REFERENCES machines(id) ON DELETE CASCADE,
    host        TEXT NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ─── wake_histories ─────────────────────────────────────────────────────────
CREATE TABLE wake_histories (
    id           BIGSERIAL PRIMARY KEY,
    machine_id   INTEGER NOT NULL REFERENCES machines(id) ON DELETE CASCADE,
    triggered_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    success      BOOLEAN NOT NULL DEFAULT TRUE,
    note         TEXT
);

-- ─── updated_at 自動更新トリガー ────────────────────────────────────────────
CREATE OR REPLACE FUNCTION update_updated_at()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = NOW();
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER machines_updated_at
    BEFORE UPDATE ON machines
    FOR EACH ROW EXECUTE FUNCTION update_updated_at();
