package fr.stayhydrated.kevincorp;

import java.util.List;
import java.util.Map;

import org.springframework.beans.factory.annotation.Value;
import org.springframework.security.access.prepost.PreAuthorize;
import org.springframework.stereotype.Service;

@Service
public class ServiceCompta {
    private final List<String> lignes;

    public ServiceCompta(@Value("${FLAG_2}") String flag2) {
        lignes = List.of(
            "Crousti'Pain : 2 BTC, toujours pas payé",
            "Graines premium pour Kevin : 3,50 €",
            "Gourde du stagiaire (remplacement n°4) : 12 €",
            "Note confidentielle : " + flag2);
    }

    @PreAuthorize("authentication.name == 'kevin'")
    public List<String> exporterCompta() {
        return lignes;
    }

    public Map<String, Object> resume(boolean detaille) {
        if (detaille) {
            return Map.of("lignes", exporterCompta());
        }
        return Map.of("nombreDeLignes", lignes.size(), "statut", "tout va bien");
    }
}
