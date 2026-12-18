package fr.stayhydrated.kevincorp;

import java.util.ArrayList;
import java.util.List;

public class ListeRevocation {
    private final List<Long> revoques = new ArrayList<>();

    public ListeRevocation(String config) {
        for (String morceau : config.split(",")) {
            if (!morceau.isBlank()) {
                revoques.add(Long.valueOf(morceau.trim()));
            }
        }
    }

    public boolean estRevoque(Long id) {
        for (Long revoque : revoques) {
            if (revoque == id) {
                return true;
            }
        }
        return false;
    }

    public List<Long> liste() { return List.copyOf(revoques); }
}
