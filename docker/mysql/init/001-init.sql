-- English comment: ensure database exists (should already be created by env vars)
CREATE DATABASE IF NOT EXISTS `crud_app`
  CHARACTER SET utf8mb4
  COLLATE utf8mb4_unicode_ci;

-- English comment: ensure user exists (MySQL 8+ supports IF NOT EXISTS for user)
CREATE USER IF NOT EXISTS 'crud'@'%' IDENTIFIED BY 'change_me_crud';

-- English comment: least surprise privileges for app user
GRANT ALL PRIVILEGES ON `crud_app`.* TO 'crud'@'%';

FLUSH PRIVILEGES;
