ALTER TABLE host ADD COLUMN roles TEXT[] NOT NULL DEFAULT '{}';

UPDATE host SET roles = roles || '{server}';
UPDATE host h SET roles = roles || '{wireguard, router}' WHERE EXISTS(SELECT 1 FROM wireguard_host wh WHERE wh.host_id=h.id);
