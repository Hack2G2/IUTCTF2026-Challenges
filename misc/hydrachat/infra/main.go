package main

import (
	"context"
	"errors"
	"log"
	"net"
	"os"
	"os/signal"
	"strings"
	"syscall"
	"time"

	tea "github.com/charmbracelet/bubbletea"
	"github.com/charmbracelet/ssh"
	"github.com/charmbracelet/wish"
	"github.com/charmbracelet/wish/activeterm"
	bm "github.com/charmbracelet/wish/bubbletea"
	"github.com/charmbracelet/wish/logging"
	gossh "golang.org/x/crypto/ssh"
)

func env(name, def string) string {
	if v := os.Getenv(name); v != "" {
		return v
	}
	return def
}

func mustFlag(name string) string {
	v := os.Getenv(name)
	if v == "" {
		log.Fatalf("%s n'est pas défini", name)
	}
	os.Unsetenv(name)
	return v
}

func notKevin(ctx ssh.Context) bool {
	return !strings.EqualFold(ctx.User(), "kevin")
}

func main() {
	flag1 := mustFlag("FLAG_1")
	flag2 := mustFlag("FLAG_2")
	flag3 := mustFlag("FLAG_3")
	seed(flag1, flag3)

	period, err := time.ParseDuration(env("BOT_PERIOD", "40s"))
	if err != nil {
		log.Fatalf("BOT_PERIOD invalide : %v", err)
	}
	go kevinBot(flag2, period)

	addr := net.JoinHostPort(env("HOST", "0.0.0.0"), env("PORT", "2222"))
	s, err := wish.NewServer(
		wish.WithAddress(addr),
		wish.WithHostKeyPath(env("HOST_KEY_PATH", "/tmp/hydrachat/hydrachat_ed25519")),
		wish.WithPublicKeyAuth(func(ctx ssh.Context, _ ssh.PublicKey) bool {
			return notKevin(ctx)
		}),
		wish.WithKeyboardInteractiveAuth(func(ctx ssh.Context, _ gossh.KeyboardInteractiveChallenge) bool {
			return notKevin(ctx)
		}),
		wish.WithMiddleware(
			bm.Middleware(teaHandler),
			activeterm.Middleware(),
			logging.Middleware(),
		),
	)
	if err != nil {
		log.Fatalf("serveur : %v", err)
	}

	done := make(chan os.Signal, 1)
	signal.Notify(done, os.Interrupt, syscall.SIGTERM)
	log.Printf("HydraChat écoute sur %s", addr)
	go func() {
		if err := s.ListenAndServe(); err != nil && !errors.Is(err, ssh.ErrServerClosed) {
			log.Fatalf("serveur : %v", err)
		}
	}()

	<-done
	ctx, cancel := context.WithTimeout(context.Background(), 10*time.Second)
	defer cancel()
	_ = s.Shutdown(ctx)
}

func teaHandler(s ssh.Session) (tea.Model, []tea.ProgramOption) {
	user := s.User()
	if r := []rune(user); len(r) > 16 {
		user = string(r[:16])
	}
	m := newModel(user, false)
	m.st = newStyles(bm.MakeRenderer(s))
	return m, []tea.ProgramOption{tea.WithAltScreen()}
}

func kevinBot(secret string, period time.Duration) {
	bot := newModel("kevin", true)
	bot.join("coffre")
	text := []rune("rappel perso, le code du coffre c'est " + secret)
	for {
		for i := range text {
			bot.input.SetValue(string(text[:i+1]))
			bot.saveDraft()
			time.Sleep(120 * time.Millisecond)
		}
		time.Sleep(20 * time.Second)
		bot.input.SetValue("")
		bot.saveDraft()
		time.Sleep(period)
	}
}
