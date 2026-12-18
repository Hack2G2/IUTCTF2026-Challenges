import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;

public final class CafeMinute {
    private static final String BANNER = """
            ╔══════════════════════╗
            ║     CAFÉ MINUTE      ║
            ║                      ║
            ║       ░   ░          ║
            ║        ░   ░         ║
            ║     █████████        ║
            ║     ██▓▓▓▓▓████      ║
            ║     ██▓▓▓▓▓█  █      ║
            ║      █▓▓▓▓█████      ║
            ║       █████          ║
            ║    ▀▀▀▀▀▀▀▀▀▀▀       ║
            ╚══════════════════════╝
            """;

    public static void main(String[] args) throws IOException {
        System.out.print(BANNER);
        System.out.println("Code de service ?");
        BufferedReader input = new BufferedReader(
                new InputStreamReader(System.in, StandardCharsets.UTF_8));
        String code = input.readLine();

        System.out.println(code != null && RecipeCheck.accepts(code)
                ? "Espresso en préparation."
                : "Code refusé.");
    }
}
