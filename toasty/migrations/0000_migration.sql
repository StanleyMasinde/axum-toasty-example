CREATE TABLE `users` (
    `id` BIGINT UNSIGNED NOT NULL AUTO_INCREMENT,
    `name` VARCHAR(191) NOT NULL,
    `username` VARCHAR(191) NOT NULL,
    `email` VARCHAR(191) NOT NULL,
    `created_at` DATETIME(6) NOT NULL,
    `updated_at` DATETIME(6) NOT NULL,
    PRIMARY KEY (`id`)
);
-- #[toasty::breakpoint]
CREATE UNIQUE INDEX `index_users_by_username` ON `users` (`username`);
-- #[toasty::breakpoint]
CREATE UNIQUE INDEX `index_users_by_email` ON `users` (`email`);
-- #[toasty::breakpoint]
CREATE TABLE `tweets` (
    `id` BIGINT UNSIGNED NOT NULL AUTO_INCREMENT,
    `user_id` BIGINT UNSIGNED NOT NULL,
    `in_repy_to` BIGINT UNSIGNED,
    `body` VARCHAR(191) NOT NULL,
    `created_at` DATETIME(6) NOT NULL,
    `updated_at` DATETIME(6) NOT NULL,
    PRIMARY KEY (`id`)
);
-- #[toasty::breakpoint]
CREATE INDEX `index_tweets_by_user_id` ON `tweets` (`user_id`);
