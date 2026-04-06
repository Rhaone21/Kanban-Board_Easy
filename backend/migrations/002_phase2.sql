-- Phase 2: Add priority, progress, start_date to cards
ALTER TABLE cards ADD COLUMN priority TEXT NOT NULL DEFAULT 'medium';
ALTER TABLE cards ADD COLUMN progress TEXT NOT NULL DEFAULT 'not_started';
ALTER TABLE cards ADD COLUMN start_date TEXT;
