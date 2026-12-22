import java.nio.file.Files;
import java.nio.file.Path;
import java.util.regex.Pattern;
import javax.xml.XMLConstants;
import javax.xml.parsers.DocumentBuilderFactory;
import javax.xml.xpath.XPathFactory;
import org.w3c.dom.Document;

/** Given the POM, checks Central metadata, attached jars, and agreement with Cargo. */
public final class PomTest {
    private PomTest() {
    }

    public static void main(String[] args) throws Exception {
        var factory = DocumentBuilderFactory.newInstance();
        factory.setFeature(XMLConstants.FEATURE_SECURE_PROCESSING, true);
        factory.setAttribute(XMLConstants.ACCESS_EXTERNAL_DTD, "");
        factory.setAttribute(XMLConstants.ACCESS_EXTERNAL_SCHEMA, "");
        Document pom = factory.newDocumentBuilder().parse(args[0]);
        var xpath = XPathFactory.newInstance().newXPath();
        for (String field : new String[] {"modelVersion", "name", "description", "url",
                "developers/developer/id", "developers/developer/name", "developers/developer/url",
                "scm/connection", "scm/developerConnection", "scm/url"}) {
            if (xpath.evaluate("/project/" + field, pom).isBlank()) {
                throw new AssertionError("missing POM field: " + field);
            }
        }
        for (String[] pair : new String[][] {{"groupId", "com.ricemath"},
                {"artifactId", "ricemath-psychro"}, {"url", "https://ricemath.com"},
                {"licenses/license[1]/name", "MIT License"},
                {"licenses/license[2]/name", "Apache License, Version 2.0"}}) {
            if (!xpath.evaluate("/project/" + pair[0], pom).equals(pair[1])) {
                throw new AssertionError("wrong POM field: " + pair[0]);
            }
        }
        var version = Pattern.compile("(?m)^version = \"([^\"]+)\"")
                .matcher(Files.readString(Path.of(args[1])));
        if (!version.find() || !version.group(1).equals(xpath.evaluate("/project/version", pom))) {
            throw new AssertionError("POM version differs from Cargo.toml");
        }
        for (String artifact : new String[] {"maven-source-plugin", "maven-javadoc-plugin"}) {
            String plugin = "/project/build/plugins/plugin[artifactId='" + artifact + "']";
            String goal = artifact.equals("maven-source-plugin") ? "jar-no-fork" : "jar";
            if (!xpath.evaluate(plugin + "/executions/execution/goals/goal", pom).equals(goal)) {
                throw new AssertionError("missing attached jar: " + artifact);
            }
        }
        if (!xpath.evaluate("count(//dependencies/dependency)", pom).equals("0")) {
            throw new AssertionError("Java package must have no dependencies");
        }
        System.out.println("pom.xml: metadata, source/javadoc jars, no dependencies, Cargo version PASS");
    }
}
