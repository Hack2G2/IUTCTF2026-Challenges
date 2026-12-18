package fr.stayhydrated.kevincorp;

import java.io.IOException;
import java.util.List;

import jakarta.servlet.FilterChain;
import jakarta.servlet.ServletException;
import jakarta.servlet.http.HttpServletRequest;
import jakarta.servlet.http.HttpServletResponse;

import org.springframework.security.authentication.UsernamePasswordAuthenticationToken;
import org.springframework.security.core.authority.SimpleGrantedAuthority;
import org.springframework.security.core.context.SecurityContextHolder;
import org.springframework.web.filter.OncePerRequestFilter;

public class FiltreJeton extends OncePerRequestFilter {
    private final Annuaire annuaire;

    public FiltreJeton(Annuaire annuaire) { this.annuaire = annuaire; }

    @Override
    protected void doFilterInternal(HttpServletRequest req, HttpServletResponse rep, FilterChain chaine)
            throws ServletException, IOException {
        String valeur = req.getHeader("X-Api-Token");
        if (valeur != null) {
            Jeton jeton = annuaire.trouverJeton(valeur);
            if (jeton == null || annuaire.revocation().estRevoque(jeton.id())) {
                rep.sendError(HttpServletResponse.SC_UNAUTHORIZED, "jeton invalide ou révoqué");
                return;
            }
            Utilisateur u = annuaire.trouver(jeton.proprietaire());
            var auth = new UsernamePasswordAuthenticationToken(
                    u.getPseudo(), null, List.of(new SimpleGrantedAuthority("ROLE_" + u.getRole().name())));
            SecurityContextHolder.getContext().setAuthentication(auth);
        }
        chaine.doFilter(req, rep);
    }
}
