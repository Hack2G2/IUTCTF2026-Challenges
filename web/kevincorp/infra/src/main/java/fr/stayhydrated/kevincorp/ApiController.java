package fr.stayhydrated.kevincorp;

import java.util.List;
import java.util.Map;

import org.springframework.beans.factory.annotation.Value;
import org.springframework.http.HttpStatus;
import org.springframework.http.ResponseEntity;
import org.springframework.security.core.Authentication;
import org.springframework.security.crypto.password.PasswordEncoder;
import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.PostMapping;
import org.springframework.web.bind.annotation.RequestBody;
import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RequestParam;
import org.springframework.web.bind.annotation.RestController;

@RestController
@RequestMapping("/api")
public class ApiController {
    private final Annuaire annuaire;
    private final PasswordEncoder encodeur;
    private final ServiceCompta compta;
    private final String flag1;
    private final String flag3;

    public ApiController(Annuaire annuaire, PasswordEncoder encodeur, ServiceCompta compta,
                         @Value("${FLAG_1}") String flag1, @Value("${FLAG_3}") String flag3) {
        this.annuaire = annuaire;
        this.encodeur = encodeur;
        this.compta = compta;
        this.flag1 = flag1;
        this.flag3 = flag3;
    }

    @PostMapping("/inscription")
    public ResponseEntity<?> inscription(@RequestBody Utilisateur u) {
        if (u.getPseudo() == null || !u.getPseudo().matches("[a-z0-9_]{3,16}")
                || u.getMotDePasse() == null || u.getMotDePasse().isBlank()) {
            return ResponseEntity.badRequest().body(Map.of("erreur", "pseudo (a-z, 0-9, _) et mot de passe obligatoires"));
        }
        if (annuaire.existe(u.getPseudo())) {
            return ResponseEntity.status(HttpStatus.CONFLICT).body(Map.of("erreur", "pseudo déjà pris"));
        }
        if (annuaire.nombre() >= Annuaire.MAX_COMPTES) {
            return ResponseEntity.status(HttpStatus.TOO_MANY_REQUESTS).body(Map.of("erreur", "trop de comptes"));
        }
        u.setMotDePasse(encodeur.encode(u.getMotDePasse()));
        if (u.getRole() == null) {
            u.setRole(Role.EMPLOYE);
        }
        annuaire.enregistrer(u);
        return ResponseEntity.status(HttpStatus.CREATED).body(u);
    }

    @GetMapping("/moi")
    public Utilisateur moi(Authentication auth) {
        return annuaire.trouver(auth.getName());
    }

    @GetMapping("/admin/tableau-de-bord")
    public Map<String, Object> tableauDeBord() {
        var jeton = annuaire.jetonKevin();
        return Map.of(
            "message", "bienvenu dans l'espace admin. " + flag1,
            "comptes", annuaire.nombre(),
            "incidents", List.of(Map.of(
                "titre", "jeton d'API de Kevin publié par erreur dans un commit",
                "jeton", jeton.valeur(),
                "id", jeton.id(),
                "statut", "RÉVOQUÉ ✅ (liste de révocation : " + annuaire.revocation().liste() + ")")));
    }

    @GetMapping("/compta/resume")
    public Map<String, Object> resume(@RequestParam(defaultValue = "false") boolean detaille) {
        return compta.resume(detaille);
    }

    @GetMapping("/compta/export")
    public List<String> export() {
        return compta.exporterCompta();
    }

    @GetMapping("/coffre")
    public ResponseEntity<?> coffre(Authentication auth) {
        if (!"kevin".equals(auth.getName())) {
            return ResponseEntity.status(HttpStatus.FORBIDDEN).body(Map.of("erreur", "le coffre est à Kevin"));
        }
        return ResponseEntity.ok(Map.of("contenu", flag3));
    }
}
