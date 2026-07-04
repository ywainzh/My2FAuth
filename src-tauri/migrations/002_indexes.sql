CREATE INDEX IF NOT EXISTS idx_accounts_order ON accounts(order_index, id);
CREATE INDEX IF NOT EXISTS idx_accounts_service_account ON accounts(service, account_name);
CREATE INDEX IF NOT EXISTS idx_account_groups_group ON account_group_assignments(group_id);
CREATE INDEX IF NOT EXISTS idx_groups_order ON groups(order_index, id);
CREATE INDEX IF NOT EXISTS idx_backups_created_at ON backups(created_at);
