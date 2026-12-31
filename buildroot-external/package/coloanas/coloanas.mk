################################################################################
#
# coloanas
#
################################################################################

COLOANAS_VERSION = 1.2.0
COLOANAS_SITE = $(BR2_EXTERNAL_COLOANAS_PATH)/package/coloanas/files
COLOANAS_SITE_METHOD = local
COLOANAS_LICENSE = AGPL-3.0-only
COLOANAS_BOARD = $(call qstrip,$(BR2_PACKAGE_COLOANAS_BOARD))
COLOANAS_BINARY = $(BR2_EXTERNAL_COLOANAS_PATH)/../core/target/$(call qstrip,$(BR2_ARCH))-unknown-linux-musl/release/coloanasd

define COLOANAS_BUILD_CMDS
	@test -f $(COLOANAS_BINARY) || { \
		echo "coloanasd not found at $(COLOANAS_BINARY)"; \
		echo "Run scripts/build-core.sh first."; exit 1; }
endef

define COLOANAS_INSTALL_TARGET_CMDS
	$(INSTALL) -D -m 0755 $(COLOANAS_BINARY) $(TARGET_DIR)/usr/sbin/coloanasd
	$(INSTALL) -D -m 0644 $(@D)/coloanasd-$(COLOANAS_BOARD).toml $(TARGET_DIR)/etc/coloanas/coloanasd.toml
endef

# coloanasd itself is supervised by busybox init (respawn entry added by the
# post-build script); only the SMB server has an init script.
define COLOANAS_INSTALL_INIT_SYSV
	$(INSTALL) -D -m 0755 $(@D)/S60ksmbd $(TARGET_DIR)/etc/init.d/S60ksmbd
endef

# Owner of shared files ("force user" in ksmbd) and the account the web
# server runs as under privilege separation. Locked, no shell, no home.
define COLOANAS_USERS
	nas 1000 nas 1000 * - /bin/false - ColoaNAS
endef

$(eval $(generic-package))
