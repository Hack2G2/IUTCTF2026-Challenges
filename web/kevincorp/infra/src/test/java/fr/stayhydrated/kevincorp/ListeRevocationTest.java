package fr.stayhydrated.kevincorp;

import static org.junit.jupiter.api.Assertions.assertTrue;

import org.junit.jupiter.api.Test;

class ListeRevocationTest {
    @Test
    void leJetonDeTestEstRevoque() {
        ListeRevocation r = new ListeRevocation("1,4242");
        assertTrue(r.estRevoque(Long.valueOf(1)));
    }
}
