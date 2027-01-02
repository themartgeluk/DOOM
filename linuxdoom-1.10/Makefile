# Compact, optimized Linux DOOM 1.10 build.
CC ?= gcc
O ?= linux

# LTO + section GC remove dead code; omit metadata/unwind tables to reduce size.
CFLAGS ?= -O2 -flto -ffunction-sections -fdata-sections -fno-ident -fno-unwind-tables -fno-asynchronous-unwind-tables -fcommon -Wall -DNORMALUNIX -DLINUX
LDFLAGS ?= -flto -Wl,--gc-sections -Wl,--as-needed -Wl,--build-id=none -s
LIBS ?= -lXext -lX11 -lnsl -lm

OBJS = \
	$(O)/doomdef.o $(O)/doomstat.o $(O)/dstrings.o \
	$(O)/i_system.o $(O)/i_sound.o $(O)/i_video.o $(O)/i_net.o \
	$(O)/tables.o $(O)/f_finale.o $(O)/f_wipe.o $(O)/d_main.o \
	$(O)/d_net.o $(O)/d_items.o $(O)/g_game.o $(O)/m_menu.o \
	$(O)/m_misc.o $(O)/m_argv.o $(O)/m_bbox.o $(O)/m_fixed.o \
	$(O)/m_swap.o $(O)/m_cheat.o $(O)/m_random.o $(O)/am_map.o \
	$(O)/p_ceilng.o $(O)/p_doors.o $(O)/p_enemy.o $(O)/p_floor.o \
	$(O)/p_inter.o $(O)/p_lights.o $(O)/p_map.o $(O)/p_maputl.o \
	$(O)/p_plats.o $(O)/p_pspr.o $(O)/p_setup.o $(O)/p_sight.o \
	$(O)/p_spec.o $(O)/p_switch.o $(O)/p_mobj.o $(O)/p_telept.o \
	$(O)/p_tick.o $(O)/p_saveg.o $(O)/p_user.o $(O)/r_bsp.o \
	$(O)/r_data.o $(O)/r_draw.o $(O)/r_main.o $(O)/r_plane.o \
	$(O)/r_segs.o $(O)/r_sky.o $(O)/r_things.o $(O)/w_wad.o \
	$(O)/wi_stuff.o $(O)/v_video.o $(O)/st_lib.o $(O)/st_stuff.o \
	$(O)/hu_stuff.o $(O)/hu_lib.o $(O)/s_sound.o $(O)/z_zone.o \
	$(O)/info.o $(O)/sounds.o

.PHONY: all release clean
all: $(O)/linuxxdoom

$(O):
	mkdir -p $@

$(O)/linuxxdoom: $(OBJS) $(O)/i_main.o | $(O)
	$(CC) $(CFLAGS) $(LDFLAGS) -o $@ $^ $(LIBS)

$(O)/%.o: %.c | $(O)
	$(CC) $(CFLAGS) -MMD -MP -c $< -o $@

-include $(OBJS:.o=.d) $(O)/i_main.d

# Small release build: optimize for size and discard unused sections/metadata.
release:
	$(MAKE) clean
	$(MAKE) CFLAGS="-Os -flto -ffunction-sections -fdata-sections -fno-ident -fno-unwind-tables -fno-asynchronous-unwind-tables -fcommon -DNDEBUG -Wall -DNORMALUNIX -DLINUX" LDFLAGS="-flto -Wl,--gc-sections -Wl,--as-needed -Wl,--build-id=none -s" all

clean:
	rm -f $(O)/*.o $(O)/*.d $(O)/linuxxdoom *.o *~ *.flc
