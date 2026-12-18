package fr.stayhydrated.kevincorp;

import java.security.SecureRandom;
import java.util.HexFormat;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;

import org.springframework.beans.factory.annotation.Value;
import org.springframework.security.crypto.password.PasswordEncoder;
import org.springframework.stereotype.Component;

@Component
public class Annuaire {
    public static final int MAX_COMPTES = 50;

    private final Map<String, Utilisateur> comptes = new ConcurrentHashMap<>();
    private final Map<String, Jeton> jetons = new ConcurrentHashMap<>();
    private final ListeRevocation revocation;
    private final Jeton jetonKevin;

    public Annuaire(PasswordEncoder encodeur, @Value("${kevincorp.jetons-revoques:1,4242}") String revoques) {
        SecureRandom alea = new SecureRandom();
        Utilisateur kevin = new Utilisateur();
        kevin.setPseudo("kevin");
        kevin.setMotDePasse(encodeur.encode(hex(alea, 24)));
        kevin.setRole(Role.ADMIN);
        comptes.put("kevin", kevin);

        ajouterJeton(new Jeton(Long.valueOf(1), "kc_test_" + hex(alea, 8), "kevin"));
        jetonKevin = new Jeton(Long.valueOf(4242), "kc_" + hex(alea, 16), "kevin");
        ajouterJeton(jetonKevin);

        revocation = new ListeRevocation(revoques);
    }

    private static String hex(SecureRandom alea, int octets) {
        byte[] b = new byte[octets];
        alea.nextBytes(b);
        return HexFormat.of().formatHex(b);
    }

    private void ajouterJeton(Jeton j) { jetons.put(j.valeur(), j); }

    public Utilisateur trouver(String pseudo) { return comptes.get(pseudo); }

    public boolean existe(String pseudo) { return comptes.containsKey(pseudo); }

    public int nombre() { return comptes.size(); }

    public void enregistrer(Utilisateur u) { comptes.put(u.getPseudo(), u); }

    public Jeton trouverJeton(String valeur) { return jetons.get(valeur); }

    public ListeRevocation revocation() { return revocation; }

    public Jeton jetonKevin() { return jetonKevin; }
}
