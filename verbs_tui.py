from __future__ import annotations

import random
import shutil
import subprocess
import threading
from dataclasses import dataclass

from textual.app import App, ComposeResult
from textual.containers import Center, Container, Vertical
from textual.reactive import reactive
from textual.widgets import Footer, Header, Static


@dataclass(frozen=True)
class IrregularVerb:
    french: str
    base: str
    preterite: str
    past_participle: str
    category: str


VERBS: list[IrregularVerb] = [
    # Trois formes identiques (p. 144)
    IrregularVerb("coûter", "cost", "cost", "cost", "3 formes identiques"),
    IrregularVerb("couper", "cut", "cut", "cut", "3 formes identiques"),
    IrregularVerb("taper", "hit", "hit", "hit", "3 formes identiques"),
    IrregularVerb("blesser, faire mal", "hurt", "hurt", "hurt", "3 formes identiques"),
    IrregularVerb("laisser", "let", "let", "let", "3 formes identiques"),
    IrregularVerb("mettre, poser", "put", "put", "put", "3 formes identiques"),
    IrregularVerb("lire", "read", "read", "read", "3 formes identiques"),
    IrregularVerb("placer, installer", "set", "set", "set", "3 formes identiques"),
    IrregularVerb("fermer", "shut", "shut", "shut", "3 formes identiques"),
    # Prétérit et participe passé identiques (p. 144)
    IrregularVerb(
        "apporter", "bring", "brought", "brought", "Prétérit = Participe passé"
    ),
    IrregularVerb(
        "construire", "build", "built", "built", "Prétérit = Participe passé"
    ),
    IrregularVerb("acheter", "buy", "bought", "bought", "Prétérit = Participe passé"),
    IrregularVerb(
        "attraper", "catch", "caught", "caught", "Prétérit = Participe passé"
    ),
    IrregularVerb(
        "rêver",
        "dream",
        "dreamt / dreamed",
        "dreamt / dreamed",
        "Prétérit = Participe passé",
    ),
    IrregularVerb("nourrir", "feed", "fed", "fed", "Prétérit = Participe passé"),
    IrregularVerb(
        "sentir (se), éprouver", "feel", "felt", "felt", "Prétérit = Participe passé"
    ),
    IrregularVerb(
        "battre (se), combattre",
        "fight",
        "fought",
        "fought",
        "Prétérit = Participe passé",
    ),
    IrregularVerb("trouver", "find", "found", "found", "Prétérit = Participe passé"),
    IrregularVerb("obtenir", "get", "got", "got", "Prétérit = Participe passé"),
    IrregularVerb(
        "accrocher, suspendre", "hang", "hung", "hung", "Prétérit = Participe passé"
    ),
    IrregularVerb("avoir", "have", "had", "had", "Prétérit = Participe passé"),
    IrregularVerb("entendre", "hear", "heard", "heard", "Prétérit = Participe passé"),
    IrregularVerb("tenir", "hold", "held", "held", "Prétérit = Participe passé"),
    IrregularVerb("garder", "keep", "kept", "kept", "Prétérit = Participe passé"),
    IrregularVerb("mener, guider", "lead", "led", "led", "Prétérit = Participe passé"),
    IrregularVerb(
        "apprendre",
        "learn",
        "learnt / learned",
        "learnt / learned",
        "Prétérit = Participe passé",
    ),
    IrregularVerb(
        "laisser, partir", "leave", "left", "left", "Prétérit = Participe passé"
    ),
    IrregularVerb("prêter", "lend", "lent", "lent", "Prétérit = Participe passé"),
    IrregularVerb("perdre", "lose", "lost", "lost", "Prétérit = Participe passé"),
    IrregularVerb(
        "faire, fabriquer", "make", "made", "made", "Prétérit = Participe passé"
    ),
    IrregularVerb("signifier", "mean", "meant", "meant", "Prétérit = Participe passé"),
    IrregularVerb(
        "rencontrer (se)", "meet", "met", "met", "Prétérit = Participe passé"
    ),
    IrregularVerb("payer", "pay", "paid", "paid", "Prétérit = Participe passé"),
    IrregularVerb("dire", "say", "said", "said", "Prétérit = Participe passé"),
    IrregularVerb("envoyer", "send", "sent", "sent", "Prétérit = Participe passé"),
    IrregularVerb("être assis(e)", "sit", "sat", "sat", "Prétérit = Participe passé"),
    # Deux formes identiques (p. 145)
    IrregularVerb("devenir", "become", "became", "become", "2 formes identiques"),
    IrregularVerb("venir", "come", "came", "come", "2 formes identiques"),
    IrregularVerb("courir", "run", "ran", "run", "2 formes identiques"),
    IrregularVerb("dormir", "sleep", "slept", "slept", "2 formes identiques"),
    IrregularVerb(
        "dépenser, passer du temps", "spend", "spent", "spent", "2 formes identiques"
    ),
    IrregularVerb("être debout", "stand", "stood", "stood", "2 formes identiques"),
    IrregularVerb("balayer", "sweep", "swept", "swept", "2 formes identiques"),
    IrregularVerb("enseigner", "teach", "taught", "taught", "2 formes identiques"),
    IrregularVerb("dire, raconter", "tell", "told", "told", "2 formes identiques"),
    IrregularVerb("penser", "think", "thought", "thought", "2 formes identiques"),
    IrregularVerb(
        "comprendre", "understand", "understood", "understood", "2 formes identiques"
    ),
    IrregularVerb("gagner", "win", "won", "won", "2 formes identiques"),
    # Trois formes différentes (p. 145)
    IrregularVerb("être", "be", "was / were", "been", "3 formes différentes"),
    IrregularVerb("porter, supporter", "bear", "bore", "borne", "3 formes différentes"),
    IrregularVerb("commencer", "begin", "began", "begun", "3 formes différentes"),
    IrregularVerb("mordre", "bite", "bit", "bitten", "3 formes différentes"),
    IrregularVerb("casser", "break", "broke", "broken", "3 formes différentes"),
    IrregularVerb("choisir", "choose", "chose", "chosen", "3 formes différentes"),
    IrregularVerb("faire", "do", "did", "done", "3 formes différentes"),
    IrregularVerb("dessiner", "draw", "drew", "drawn", "3 formes différentes"),
    IrregularVerb("boire", "drink", "drank", "drunk", "3 formes différentes"),
    IrregularVerb("conduire", "drive", "drove", "driven", "3 formes différentes"),
    IrregularVerb("manger", "eat", "ate", "eaten", "3 formes différentes"),
    IrregularVerb("tomber", "fall", "fell", "fallen", "3 formes différentes"),
    IrregularVerb("voler", "fly", "flew", "flown", "3 formes différentes"),
    IrregularVerb("oublier", "forget", "forgot", "forgotten", "3 formes différentes"),
    IrregularVerb("donner", "give", "gave", "given", "3 formes différentes"),
    IrregularVerb("aller", "go", "went", "gone", "3 formes différentes"),
    IrregularVerb("grandir, pousser", "grow", "grew", "grown", "3 formes différentes"),
    IrregularVerb("cacher", "hide", "hid", "hidden", "3 formes différentes"),
    IrregularVerb("connaître, savoir", "know", "knew", "known", "3 formes différentes"),
    IrregularVerb(
        "être étendu(e), allongé(e)", "lie", "lay", "lain", "3 formes différentes"
    ),
    IrregularVerb(
        "monter, chevaucher", "ride", "rode", "ridden", "3 formes différentes"
    ),
    IrregularVerb("sonner, téléphoner", "ring", "rang", "rung", "3 formes différentes"),
    IrregularVerb("lever (se)", "rise", "rose", "risen", "3 formes différentes"),
    IrregularVerb("voir", "see", "saw", "seen", "3 formes différentes"),
    IrregularVerb("montrer", "show", "showed", "shown", "3 formes différentes"),
    IrregularVerb("chanter", "sing", "sang", "sung", "3 formes différentes"),
    IrregularVerb("parler", "speak", "spoke", "spoken", "3 formes différentes"),
    IrregularVerb("dérober", "steal", "stole", "stolen", "3 formes différentes"),
    IrregularVerb("jurer", "swear", "swore", "sworn", "3 formes différentes"),
    IrregularVerb("nager", "swim", "swam", "swum", "3 formes différentes"),
    IrregularVerb("prendre", "take", "took", "taken", "3 formes différentes"),
    IrregularVerb("jeter", "throw", "threw", "thrown", "3 formes différentes"),
    IrregularVerb("réveiller (se)", "wake", "woke", "woken", "3 formes différentes"),
    IrregularVerb("porter", "wear", "wore", "worn", "3 formes différentes"),
    IrregularVerb("écrire", "write", "wrote", "written", "3 formes différentes"),
]


class IrregularVerbsApp(App):
    """Application TUI pour réviser les verbes irréguliers anglais à l'oral."""

    CSS = """
    Screen {
        background: #0f172a;
        color: #f8fafc;
        align: center middle;
    }

    #main-container {
        width: 84;
        max-width: 95%;
        height: auto;
        padding: 1 2;
        background: #1e293b;
        border: round #38bdf8;
    }

    #stats-bar {
        text-align: center;
        padding: 0 1 1 1;
        color: #94a3b8;
    }

    #card {
        padding: 2 3;
        background: #0f172a;
        border: solid #334155;
        margin-bottom: 1;
    }

    #french-label {
        text-align: center;
        color: #38bdf8;
        text-style: bold;
        margin-bottom: 1;
    }

    #french-word {
        text-align: center;
        color: #ffffff;
        text-style: bold;
        margin-bottom: 1;
    }

    #spoken-hint {
        text-align: center;
        color: #cbd5e1;
        margin-bottom: 1;
    }

    #solution-box {
        text-align: center;
        color: #4ade80;
        padding: 1;
        border-top: dashed #334155;
        margin-top: 1;
    }

    #question-box {
        text-align: center;
        color: #facc15;
        text-style: bold;
        margin-top: 1;
    }

    #feedback-box {
        text-align: center;
        color: #e2e8f0;
        margin-top: 1;
    }

    #bottom-help {
        background: #172033;
        border: solid #475569;
        padding: 1 2;
        color: #e2e8f0;
        text-align: center;
    }
    """

    BINDINGS = [
        ("space", "reveal", "Afficher solution"),
        ("l", "speak", "Lire en anglais"),
        ("m", "toggle_mute", "Activer/désactiver la diction"),
        ("o", "answer_yes", "Oui (connu)"),
        ("y", "answer_yes", "Oui (connu)"),
        ("n", "answer_no", "Non (à revoir)"),
        ("r", "restart", "Recommencer"),
        ("q", "quit", "Quitter"),
    ]

    revealed: reactive[bool] = reactive(False)
    feedback: reactive[str] = reactive("")

    def __init__(self) -> None:
        super().__init__()
        self.remaining: list[IrregularVerb] = list(VERBS)
        random.shuffle(self.remaining)
        self.current_verb: IrregularVerb | None = (
            self.remaining[0] if self.remaining else None
        )
        self.completed_count: int = 0
        self._speech_request_id = 0
        self.muted = True

    def compose(self) -> ComposeResult:
        yield Header(show_clock=True)
        with Center():
            with Container(id="main-container"):
                yield Static("", id="stats-bar")
                with Vertical(id="card"):
                    yield Static("TRADUCTION EN FRANÇAIS", id="french-label")
                    yield Static("", id="french-word")
                    yield Static(
                        "Réfléchis puis dis les 3 formes à voix haute (Base • Prétérit • Participe passé).",
                        id="spoken-hint",
                    )
                    yield Static("", id="solution-box")
                    yield Static("", id="question-box")
                    yield Static("", id="feedback-box")
                yield Static("", id="bottom-help")
        yield Footer()

    def on_mount(self) -> None:
        self.title = "Révision Verbes Irréguliers"
        self.sub_title = "Mode oral • TUI avec uv"
        self._refresh_ui()

    def _pick_next_verb(self, exclude_current: IrregularVerb | None = None) -> None:
        if not self.remaining:
            self.current_verb = None
            return
        if len(self.remaining) == 1:
            self.current_verb = self.remaining[0]
            return
        candidates = [v for v in self.remaining if v != exclude_current]
        self.current_verb = random.choice(candidates if candidates else self.remaining)

    def _refresh_ui(self) -> None:
        stats = self.query_one("#stats-bar", Static)
        french_word = self.query_one("#french-word", Static)
        spoken_hint = self.query_one("#spoken-hint", Static)
        solution_box = self.query_one("#solution-box", Static)
        question_box = self.query_one("#question-box", Static)
        feedback_box = self.query_one("#feedback-box", Static)
        bottom_help = self.query_one("#bottom-help", Static)

        total_initial = len(VERBS)
        rem_count = len(self.remaining)

        stats.update(
            f"Verbes restants : [bold #38bdf8]{rem_count}[/bold #38bdf8] / {total_initial}   |   "
            f"Validés : [bold #4ade80]{self.completed_count}[/bold #4ade80]"
        )

        if self.current_verb is None:
            french_word.update("🎉 Bravo ! Tous les verbes ont été validés !")
            spoken_hint.update(
                "Tu peux recommencer une session ou quitter le programme."
            )
            solution_box.update("")
            question_box.update("")
            feedback_box.update(self.feedback)
            bottom_help.update(
                "[bold #38bdf8]R[/bold #38bdf8] : Recommencer une session   |   "
                "[bold #f87171]Q[/bold #f87171] ou [bold #f87171]Ctrl+C[/bold #f87171] : Quitter le programme"
            )
            return

        v = self.current_verb
        french_word.update(f"« {v.french} »")
        spoken_hint.update(
            f"Catégorie : [italic #94a3b8]{v.category}[/italic #94a3b8] — "
            "Réfléchis puis écoute ou dis les conjugaisons à l'oral."
        )

        if not self.revealed:
            solution_box.update(
                "[dim]Conjugaisons masquées — appuie sur ESPACE pour afficher la solution.[/dim]"
            )
            question_box.update("")
        else:
            solution_box.update(
                f"[bold #f8fafc]Base verbale :[/bold #f8fafc] [bold #4ade80]{v.base}[/bold #4ade80]   •   "
                f"[bold #f8fafc]Prétérit :[/bold #f8fafc] [bold #4ade80]{v.preterite}[/bold #4ade80]   •   "
                f"[bold #f8fafc]Participe passé :[/bold #f8fafc] [bold #4ade80]{v.past_participle}[/bold #4ade80]"
            )
            question_box.update(
                "Connaissais-tu ce verbe ?  ([bold #4ade80]O[/bold #4ade80] = Oui, retirer  /  [bold #f87171]N[/bold #f87171] = Non, garder)"
            )

        feedback_box.update(self.feedback)

        bottom_help.update(
            f"[bold #38bdf8]ESPACE[/bold #38bdf8] : Afficher la solution   |   "
            f"[bold #38bdf8]L[/bold #38bdf8] : Lire en anglais   |   "
            f"[bold #facc15]M[/bold #facc15] : Diction "
            f"{'MUETTE' if self.muted else 'activée'}   |   "
            f"Connu ? [bold #4ade80]O[/bold #4ade80] Oui / [bold #f87171]N[/bold #f87171] Non   |   "
            f"Restants : [bold #facc15]{rem_count}[/bold #facc15]   |   "
            f"[bold #f87171]Q[/bold #f87171] / [bold #f87171]Ctrl+C[/bold #f87171] : Quitter"
        )

    def action_reveal(self) -> None:
        if self.current_verb is not None and not self.revealed:
            self.revealed = True
            self.feedback = ""
            self._refresh_ui()
            self.action_speak()

    def action_speak(self) -> None:
        if not self.muted and self.revealed and self.current_verb is not None:
            self._speak_verb(self.current_verb)

    def action_toggle_mute(self) -> None:
        self.muted = not self.muted
        state = "désactivée" if self.muted else "activée"
        self.feedback = f"[bold #38bdf8]Diction {state}.[/bold #38bdf8]"
        self._refresh_ui()

    def _speak_verb(self, verb: IrregularVerb) -> None:
        if self.muted:
            return
        speech_engine = shutil.which("spd-say")
        if speech_engine is not None:
            command_prefix = [speech_engine, "-l", "en", "-w"]
        else:
            speech_engine = shutil.which("say")
            if speech_engine is None:
                return
            command_prefix = [speech_engine]

        def spoken_form(form: str) -> str:
            return form.replace(" / ", " or ").replace("/", " or ")

        text = (
            f"{spoken_form(verb.base)}, "
            f"{spoken_form(verb.preterite)}, "
            f"{spoken_form(verb.past_participle)}."
        )
        self._speech_request_id += 1
        request_id = self._speech_request_id

        def speak() -> None:
            if request_id != self._speech_request_id:
                return
            try:
                subprocess.run(
                    [*command_prefix, text],
                    stdin=subprocess.DEVNULL,
                    stdout=subprocess.DEVNULL,
                    stderr=subprocess.DEVNULL,
                    timeout=30,
                    check=False,
                )
            except (OSError, subprocess.TimeoutExpired):
                pass

        threading.Thread(target=speak, daemon=True).start()

    def action_answer_yes(self) -> None:
        if self.current_verb is None or not self.revealed:
            return
        known_verb = self.current_verb
        self.remaining = [v for v in self.remaining if v != known_verb]
        self.completed_count += 1
        self.revealed = False
        self.feedback = f"[bold #4ade80]✔ « {known_verb.base} » retiré de la liste à réviser.[/bold #4ade80]"
        self._pick_next_verb()
        self._refresh_ui()

    def action_answer_no(self) -> None:
        if self.current_verb is None or not self.revealed:
            return
        missed_verb = self.current_verb
        self.revealed = False
        self.feedback = f"[bold #facc15]↻ « {missed_verb.base} » reste dans la liste à réviser.[/bold #facc15]"
        self._pick_next_verb(exclude_current=missed_verb)
        self._refresh_ui()

    def action_restart(self) -> None:
        self.remaining = list(VERBS)
        random.shuffle(self.remaining)
        self.completed_count = 0
        self.revealed = False
        self.feedback = "[bold #38bdf8]Nouvelle session démarrée ![/bold #38bdf8]"
        self.current_verb = self.remaining[0] if self.remaining else None
        self._refresh_ui()


def main() -> None:
    IrregularVerbsApp().run()


if __name__ == "__main__":
    main()
