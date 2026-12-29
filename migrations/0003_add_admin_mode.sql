-- Admins see the delete buttons only after switching on admin mode.
-- It belongs to one login session and is off again after logging out.
ALTER TABLE sessions ADD COLUMN admin_mode INTEGER NOT NULL DEFAULT 0;