package main

import (
	"fmt"
	"strings"
	"sync"
	"time"

	"github.com/charmbracelet/bubbles/textinput"
	tea "github.com/charmbracelet/bubbletea"
	"github.com/charmbracelet/lipgloss"
)


type channel struct {
	name  string
	topic string
	admin bool
}

var channels = []*channel{
	{name: "general", topic: "on parle de tout. surtout d'hydratation."},
	{name: "blabla", topic: "memes, photos de Kevin, recettes de croissant"},
	{name: "coffre", admin: true},
}

func findChannel(name string) *channel {
	for _, c := range channels {
		if c.name == name {
			return c
		}
	}
	return nil
}

type store struct {
	mu   sync.Mutex
	msgs map[string][]string
}

var history = &store{msgs: map[string][]string{}}

func (s *store) load(ch string) []string {
	s.mu.Lock()
	defer s.mu.Unlock()
	return append([]string(nil), s.msgs[ch]...)
}

func (s *store) add(ch, line string) {
	s.mu.Lock()
	defer s.mu.Unlock()
	s.msgs[ch] = append(s.msgs[ch], line)
	if len(s.msgs[ch]) > 50 {
		s.msgs[ch] = s.msgs[ch][len(s.msgs[ch])-50:]
	}
}

func seed(flag1, flag3 string) {
	findChannel("coffre").topic = "le coffre de Kevin. " + flag1
	history.add("general", "kevin: bienvenu sur HydraChat. c'est en Go maintenant, donc c'est securisé")
	history.add("general", "stagiaire: j'ai tout réécrit en 1 week-end :)")
	history.add("blabla", "stagiaire: quelqu'un a vu ma gourde ?")
	history.add("coffre", "kevin: compta de novembre : 2 BTC Crousti'Pain, toujours pas payé")
	history.add("coffre", "kevin: graines premium : 3,50 €")
	history.add("coffre", "kevin: sauvegarde du coffre : "+flag3)
}


var draftsMu sync.Mutex

var defaultModel = model{
	current: "general",
	drafts:  map[string]string{},
}

type model struct {
	user     string
	admin    bool
	current  string
	drafts   map[string]string
	lines    []string
	input    textinput.Model
	status   string
	pending  bool
	export   []string
	exportOf string
	width    int
	height   int
	st       styles
}

func newModel(user string, admin bool) model {
	m := defaultModel
	m.user = user
	m.admin = admin
	ti := textinput.New()
	ti.Placeholder = "écrivé un message ou /aide"
	ti.CharLimit = 200
	ti.Width = 60
	ti.Focus()
	m.input = ti
	m.join("general")
	return m
}

func (m *model) join(name string) {
	c := findChannel(name)
	if c == nil {
		m.status = "salon inconnu : " + name
		return
	}
	m.current = c.name
	m.input.SetValue("")
	if c.admin && !m.admin {
		m.lines = nil
		m.status = "historique verrouillé. seul Kevin peut faire /export ici."
		return
	}
	m.lines = history.load(c.name)
	m.status = ""
}

func (m *model) saveDraft() {
	v := m.input.Value()
	if strings.HasPrefix(v, "/") {
		return
	}
	draftsMu.Lock()
	m.drafts[m.current] = v
	draftsMu.Unlock()
}

func (m model) draft() string {
	draftsMu.Lock()
	defer draftsMu.Unlock()
	return m.drafts[m.current]
}


type tickMsg time.Time

type exportMsg struct{ ok bool }

func tick() tea.Cmd {
	return tea.Tick(time.Second, func(t time.Time) tea.Msg { return tickMsg(t) })
}

func canExport(user, ch string) bool {
	c := findChannel(ch)
	return c != nil && (!c.admin || user == "kevin")
}

func checkRights(user, ch string) tea.Cmd {
	return func() tea.Msg {
		time.Sleep(2 * time.Second)
		return exportMsg{ok: canExport(user, ch)}
	}
}

func (m model) Init() tea.Cmd {
	return tea.Batch(textinput.Blink, tick())
}

func (m model) Update(msg tea.Msg) (tea.Model, tea.Cmd) {
	switch msg := msg.(type) {
	case tea.WindowSizeMsg:
		m.width, m.height = msg.Width, msg.Height
		return m, nil

	case tickMsg:
		if c := findChannel(m.current); c != nil && (!c.admin || m.admin) {
			m.lines = history.load(m.current)
		}
		return m, tick()

	case exportMsg:
		m.pending = false
		if !msg.ok {
			m.status = "accès refusé : seul Kevin peut exporter ce salon."
			return m, nil
		}
		m.export = history.load(m.current)
		m.exportOf = m.current
		m.status = "export terminé."
		return m, nil

	case tea.KeyMsg:
		if m.export != nil {
			if msg.String() == "enter" || msg.String() == "esc" {
				m.export = nil
			}
			return m, nil
		}
		switch msg.String() {
		case "ctrl+c":
			return m, tea.Quit
		case "tab":
			for i, c := range channels {
				if c.name == m.current {
					m.join(channels[(i+1)%len(channels)].name)
					break
				}
			}
			return m, nil
		case "enter":
			return m.submit()
		}
	}

	var cmd tea.Cmd
	before := m.input.Value()
	m.input, cmd = m.input.Update(msg)
	if m.input.Value() != before {
		m.saveDraft()
	}
	return m, cmd
}

func (m model) submit() (tea.Model, tea.Cmd) {
	text := strings.TrimSpace(m.input.Value())
	m.input.SetValue("")
	m.saveDraft()
	switch {
	case text == "":
		return m, nil
	case text == "/aide":
		m.status = "/join <salon> · /salons · /export · /quitter · Tab = salon suivant"
	case text == "/salons":
		m.status = "salons : " + strings.Join(m.visibleChannels(), ", ")
	case strings.HasPrefix(text, "/join "):
		m.join(strings.TrimPrefix(strings.TrimSpace(strings.TrimPrefix(text, "/join ")), "#"))
	case text == "/export":
		if m.pending {
			return m, nil
		}
		m.pending = true
		m.status = "vérification des droits…"
		return m, checkRights(m.user, m.current)
	case text == "/quitter":
		return m, tea.Quit
	case strings.HasPrefix(text, "/"):
		m.status = "commande inconnu. /aide"
	default:
		if c := findChannel(m.current); c.admin && !m.admin {
			m.status = "salon en lecture seule."
			return m, nil
		}
		history.add(m.current, m.user+": "+text)
		m.lines = history.load(m.current)
	}
	return m, nil
}


type styles struct {
	title, accent, dim, box lipgloss.Style
}

func newStyles(r *lipgloss.Renderer) styles {
	cyan := lipgloss.Color("#3fe8ff")
	dim := lipgloss.Color("#7f8db3")
	return styles{
		title:  r.NewStyle().Bold(true).Foreground(cyan),
		accent: r.NewStyle().Foreground(cyan),
		dim:    r.NewStyle().Foreground(dim),
		box:    r.NewStyle().Border(lipgloss.RoundedBorder()).BorderForeground(cyan).Padding(0, 1),
	}
}

func (m model) visibleChannels() []string {
	var out []string
	for _, c := range channels {
		if c.admin && !m.admin {
			continue
		}
		out = append(out, c.name)
	}
	return out
}

func (m model) View() string {
	if m.export != nil {
		body := strings.Join(m.export, "\n")
		if body == "" {
			body = "(vide)"
		}
		return m.st.box.Render(
			m.st.title.Render("Export de #"+m.exportOf) + "\n\n" + body + "\n\n" +
				m.st.dim.Render("Entrée pour fermé"))
	}

	var side strings.Builder
	side.WriteString(m.st.title.Render("SALONS") + "\n")
	for _, name := range m.visibleChannels() {
		if name == m.current {
			side.WriteString(m.st.accent.Render("› #"+name) + "\n")
		} else {
			side.WriteString("  #" + name + "\n")
		}
	}

	topic := ""
	if c := findChannel(m.current); c != nil {
		topic = c.topic
	}
	lines := m.lines
	if len(lines) > 12 {
		lines = lines[len(lines)-12:]
	}
	var main strings.Builder
	main.WriteString(m.st.title.Render("#"+m.current) + "  " + m.st.dim.Render(topic) + "\n\n")
	for _, l := range lines {
		main.WriteString(l + "\n")
	}
	if d := m.draft(); d != "" && d != m.input.Value() {
		main.WriteString("\n" + m.st.dim.Render("brouillon sauvegardé : "+d) + "\n")
	}

	header := m.st.title.Render("💧 HYDRACHAT") + m.st.dim.Render("  connecté en tant que "+m.user+"  ·  maintenant en Go, donc securisé")
	cols := lipgloss.JoinHorizontal(lipgloss.Top,
		m.st.box.Width(18).Render(side.String()),
		m.st.box.Width(64).Render(main.String()))
	footer := m.input.View() + "\n" + m.st.dim.Render(m.status)
	return fmt.Sprintf("%s\n%s\n%s", header, cols, footer)
}
