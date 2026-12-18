package fr.stayhydrated.kevincorp;

import org.springframework.context.annotation.Bean;
import org.springframework.context.annotation.Configuration;
import org.springframework.security.config.Customizer;
import org.springframework.security.config.annotation.method.configuration.EnableMethodSecurity;
import org.springframework.security.config.annotation.web.builders.HttpSecurity;
import org.springframework.security.config.http.SessionCreationPolicy;
import org.springframework.security.core.userdetails.User;
import org.springframework.security.core.userdetails.UserDetailsService;
import org.springframework.security.core.userdetails.UsernameNotFoundException;
import org.springframework.security.crypto.bcrypt.BCryptPasswordEncoder;
import org.springframework.security.crypto.password.PasswordEncoder;
import org.springframework.security.web.SecurityFilterChain;
import org.springframework.security.web.authentication.www.BasicAuthenticationFilter;

@Configuration
@EnableMethodSecurity
public class ConfigSecurite {

    @Bean
    PasswordEncoder encodeur() { return new BCryptPasswordEncoder(); }

    @Bean
    UserDetailsService utilisateurs(Annuaire annuaire) {
        return pseudo -> {
            Utilisateur u = annuaire.trouver(pseudo);
            if (u == null) throw new UsernameNotFoundException(pseudo);
            return User.withUsername(u.getPseudo()).password(u.getMotDePasse()).roles(u.getRole().name()).build();
        };
    }

    @Bean
    SecurityFilterChain chaine(HttpSecurity http, Annuaire annuaire) throws Exception {
        http.csrf(c -> c.disable())
            .sessionManagement(s -> s.sessionCreationPolicy(SessionCreationPolicy.STATELESS))
            .httpBasic(Customizer.withDefaults())
            .addFilterBefore(new FiltreJeton(annuaire), BasicAuthenticationFilter.class)
            .authorizeHttpRequests(a -> a
                .requestMatchers("/", "/index.html", "/error", "/api/inscription").permitAll()
                .requestMatchers("/api/admin/**").hasRole("ADMIN")
                .anyRequest().authenticated());
        return http.build();
    }
}
